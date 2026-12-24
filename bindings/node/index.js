import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));

const binding =
  typeof process.versions.bun === "string"
    ? // Support `bun build --compile` by being statically analyzable enough to find the .node file at build-time
      await import(
        `${root}/prebuilds/${process.platform}-${process.arch}/tree-sitter-lp.node`
      )
    : (await import("node-gyp-build")).default(root);

try {
  const nodeTypes = await import(`${root}/src/node-types.json`, {
    with: { type: "json" },
  });
  binding.nodeTypeInfo = nodeTypes.default;
} catch {
  // A `bun build --compile` executable has no package files next to it; the
  // language itself still works there.
}

// Read on first access. Every query ships with the package, so a missing file
// throws instead of leaving the property undefined.
const queries = [
  ["HIGHLIGHTS_QUERY", "highlights.scm"],
  ["LOCALS_QUERY", "locals.scm"],
  ["FOLDS_QUERY", "folds.scm"],
  ["INDENTS_QUERY", "indents.scm"],
  ["TAGS_QUERY", "tags.scm"],
];

for (const [prop, file] of queries) {
  Object.defineProperty(binding, prop, {
    configurable: true,
    enumerable: true,
    get() {
      const value = readFileSync(`${root}/queries/${file}`, "utf8");
      Object.defineProperty(binding, prop, { value, enumerable: true });
      return value;
    },
  });
}

export default binding;
