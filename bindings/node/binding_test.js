import assert from "node:assert";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import Parser from "tree-sitter";
import language from "./index.js";

// Taken before `setLanguage`, which adds a property of its own.
const exported = Object.keys(language);

const root = fileURLToPath(new URL("../..", import.meta.url));

/** `queries/folds.scm` is exported as `FOLDS_QUERY`. */
const queries = readdirSync(`${root}/queries`)
  .filter((file) => file.endsWith(".scm"))
  .map((file) => [
    `${file.slice(0, -".scm".length).toUpperCase()}_QUERY`,
    file,
  ]);

test("parses a model", () => {
  const parser = new Parser();
  parser.setLanguage(language);
  const tree = parser.parse("min\n obj: x\nst\n c1: x >= 1\nend\n");
  assert.strictEqual(tree.rootNode.type, "source_file");
  assert.strictEqual(tree.rootNode.hasError, false);
});

test("every query file is exported and compiles", () => {
  assert.ok(queries.length > 0, "no query files found");
  for (const [name, file] of queries) {
    const source = readFileSync(`${root}/queries/${file}`, "utf8");
    assert.strictEqual(language[name], source, name);
    // The value is cached by the first read.
    assert.strictEqual(language[name], source, name);
    assert.doesNotThrow(() => new Parser.Query(language, source), name);
  }
});

test("exports exactly what index.d.ts declares", () => {
  const types = readFileSync(`${root}/bindings/node/index.d.ts`, "utf8");
  const [, body] = types.split("declare const binding: {");
  const declared = [...body.matchAll(/^  (\w+)\??:/gm)].map(([, name]) => name);
  assert.deepStrictEqual(exported.toSorted(), declared.toSorted());
  for (const [name] of queries) assert.ok(declared.includes(name), name);
  for (const name of declared) assert.ok(language[name] !== undefined, name);
});

test("node types describe the grammar", () => {
  const file = readFileSync(`${root}/src/node-types.json`, "utf8");
  assert.deepStrictEqual(language.nodeTypeInfo, JSON.parse(file));
});

test("the npm package contains every file the binding reads", () => {
  const output = execFileSync("npm", ["pack", "--dry-run", "--json"], {
    cwd: root,
    encoding: "utf8",
    shell: process.platform === "win32",
  });
  // An array up to npm 11, an object keyed by package name after it.
  const [manifest] = Object.values(JSON.parse(output));
  const packed = new Set(manifest.files.map(({ path }) => path));
  for (const path of [
    "binding.gyp",
    "bindings/node/binding.cc",
    "bindings/node/index.d.ts",
    "bindings/node/index.js",
    "src/node-types.json",
    "src/parser.c",
    "src/scanner.c",
    "src/tree_sitter/alloc.h",
    "src/tree_sitter/parser.h",
    ...queries.map(([, file]) => `queries/${file}`),
  ]) {
    assert.ok(packed.has(path), `${path} is not packed`);
  }
});
