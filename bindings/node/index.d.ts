type BaseNode = {
  type: string;
  named: boolean;
};

type ChildNode = {
  multiple: boolean;
  required: boolean;
  types: BaseNode[];
};

type NodeInfo = BaseNode & {
  /** Set on the start rule. */
  root?: boolean;
  /** Set on nodes that may appear anywhere, such as comments. */
  extra?: boolean;
  /** Only on supertypes. */
  subtypes?: BaseNode[];
  /** Absent, like `children`, on nodes that are always leaves. */
  fields?: { [name: string]: ChildNode };
  children?: ChildNode;
};

/**
 * The tree-sitter language object for this grammar.
 *
 * @see {@linkcode https://tree-sitter.github.io/node-tree-sitter/interfaces/Parser.Language.html Parser.Language}
 *
 * @example
 * import Parser from "tree-sitter";
 * import Lp from "tree-sitter-lp";
 *
 * const parser = new Parser();
 * parser.setLanguage(Lp);
 * const tree = parser.parse("min\n x\nst\n x >= 0\nend\n");
 */
declare const binding: {
  /**
   * The inner language object.
   * @private
   */
  language: unknown;

  /**
   * The content of the `node-types.json` file for this grammar.
   *
   * @see {@linkplain https://tree-sitter.github.io/tree-sitter/using-parsers/6-static-node-types Static Node Types}
   */
  nodeTypeInfo: NodeInfo[];

  /** The syntax highlighting query for this grammar. */
  HIGHLIGHTS_QUERY: string;

  /** The local variable query for this grammar. */
  LOCALS_QUERY: string;

  /** The code folding query for this grammar. */
  FOLDS_QUERY: string;

  /** The indentation query for this grammar. */
  INDENTS_QUERY: string;

  /** The symbol tagging query for this grammar. */
  TAGS_QUERY: string;
};

export default binding;
