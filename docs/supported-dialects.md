# Supported dialects

This page says which LP dialect constructs `tree-sitter-lp` parses, which lp_parser_rs reads, and what each solver's format is documented to support. A solver column records what the repository's sources or the solver's own documentation say; [Solver documentation](#solver-documentation) lists the pages.

## How to read the matrix

| Mark | Meaning |
| --- | --- |
| yes | The source (grammar, lp_parser_rs code, tests or its README) supports the construct. |
| check | Supported syntactically; lp_parser_rs performs a semantic check on top (see [Semantic checks](#semantic-checks)). |
| no | The source says the construct is not supported. |
| — | The sources in this repository do not state a position for this dialect. This is not a claim that the dialect lacks the construct. |
| unverified | No evidence in this repository. |

Sources:

- **tree-sitter-lp**: `grammar.js` and the corpus in `test/corpus/`.
- **lp_parser_rs**: its README table and `rust/src/lexer.rs`, `rust/src/assemble.rs`. The reader is documented as accepting the CPLEX, Gurobi, FICO Xpress and Mosek dialects.
- **CPLEX** and **Gurobi**: the dialect named in lp_parser_rs's README row for the construct, or the solver's own documentation.
- **HiGHS**: the grammar documented in its LP reader, for the rows that say *yes* or *no*.
- **PuLP**, and the other HiGHS rows: no source in this repository. They stay *unverified* until fixtures for them exist and are tested (see [Evidence](#evidence)).

## Matrix

| Construct | LP syntax | tree-sitter-lp | lp_parser_rs | CPLEX | Gurobi | HiGHS | PuLP |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sense (`min`, `max` and variants) | `Minimize`, `Maximise`, `maximum`, ... | yes | yes | — | — | unverified | unverified |
| Linear objective and constraints | `obj: x + 2 y`, `c1: x + y <= 4` | yes | yes | yes | yes | unverified | unverified |
| `Subject To` section | `Subject To`, `such that`, `st`, `s.t.` | yes | yes | yes | yes | yes | unverified |
| `Subject To` as `subj to` | `subj to` (Mosek) | yes | no | — | — | — | unverified |
| Bounds section | `Bounds`, `x <= 4`, `x free` | yes | yes | — | — | unverified | unverified |
| Generals / Integers / Binaries | `Generals`, `Integers`, `Binaries` | yes | yes | — | — | unverified | unverified |
| Semi-continuous variables | `Semi-Continuous` | yes | yes | yes | — | unverified | unverified |
| Semi-integer variables | variable in `Generals` and `Semi-Continuous` | yes | yes | yes | — | unverified | unverified |
| SOS sets | `s1: S1 ::` with `x:1` entries | yes | yes | — | — | unverified | unverified |
| Lazy constraints | `Lazy Constraints` section | yes | yes | yes | yes | — | unverified |
| Laziness level | `Lazy Constraints 2` | yes | no | — | yes | — | unverified |
| User cuts | `User Cuts` section | yes | yes | yes | — | unverified | unverified |
| Indicator constraints | `c: b = 1 -> x + y <= 3` | yes | yes | yes | yes | no | unverified |
| Indicator `<->` | `c: b = 1 <-> x + y <= 3` | yes | no | written, not documented | — | no | unverified |
| Indicator `<-` | `c: b = 1 <- x + y <= 3` | no | no | — | — | no | unverified |
| Quadratic objective | `[ x ^ 2 + x * y ] / 2` | yes | check (`/ 2` required) | yes | yes | unverified | unverified |
| Quadratic constraint | `c: x + [ x ^ 2 ] <= 4` | yes | yes | — | — | unverified | unverified |
| General constraints | `General Constraints`, `g: r = MAX ( x , y )` | yes | check (function set) | — | yes | — | unverified |
| Headers `gencons`, `g.c.` | `gencons` alone on its line | yes | no | — | yes | — | unverified |
| General function `NORM` | `r = NORM ( 2 ) ( x , y )` | yes | no | — | yes | — | unverified |
| General function `PWL` | `y = PWL ( x ) : (0, 1) (1, 2)` | yes | no | — | yes | — | unverified |
| Function constraints | `( FuncPieces=2 ) y = POLY ( 5 x ^ 3 + 2 )` | yes | no | — | yes | — | unverified |
| Expression trees | `y = NL : ( LOG , -1 , -1 ) ...`, `Nonlinear Constraints`, `Nonlinear Objective` | yes | no | — | yes | — | unverified |
| Piecewise-linear objectives | `PWLObj` section, `x: (1, 1) (2, 2)` | yes | no | — | yes | — | unverified |
| Piecewise-linear constraints | `Pwl` section, `p: y = x 0.5 (0, 0) (1, 1) 2` | yes | no | yes | — | — | unverified |
| Multi-objective | `Minimize multi-objectives`, `OBJ: Priority=2` | yes | yes | — | yes | unverified | unverified |
| Ranged constraints | `lo <= expr <= hi` | yes | check (operators agree) | — | — | unverified | unverified |
| Flipped constraints | `3 <= x + y` | yes | yes | — | — | unverified | unverified |
| Operators `=<`, `=>` | `c: x =< 4` | yes | yes | yes | — | yes | unverified |
| Operator `==` | `c: x == 4` | yes | no | — | — | yes | unverified |
| Coefficient with `*` | `3 * x` | yes | no | — | — | yes | unverified |
| Several signs | `x + -3 y` | yes | no | — | — | yes | unverified |
| Infinity spellings | `inf`, `infinity`, `-inf` (any case) | yes | yes | — | — | unverified | unverified |
| Line comments | `\ text` | yes | yes | yes | — | unverified | unverified |
| Block comments | `\* text *\` | yes | yes | — | — | unverified | unverified |
| Names with `[`, `]`, `%`, `>` | `x[1]`, `ArcFlow%>%[0]` | yes | yes | — | yes | unverified | unverified |

Notes on the rows:

- Quadratic objectives: lp_parser_rs's README requires the `/ 2` ("as in CPLEX and Gurobi"). The grammar accepts the block with or without it.
- General constraints: lp_parser_rs supports `MAX`, `MIN`, `ABS`, `AND` and `OR`. Its README says `PWL` is not supported. The other functions and shapes follow the [Gurobi LP format](https://docs.gurobi.com/projects/optimizer/en/current/reference/fileformats/modelformats.html), as do `NL` and the nonlinear sections, `PWLObj`, the laziness level and the headers `gencons` and `g.c.`.
- Indicators: CPLEX [documents](https://www.ibm.com/docs/en/icos/22.1.2?topic=representation-mip-features-in-lp-file-format) `->` only, but the LP files it exports hold `<->` for equivalences, as in [this IBM community thread](https://community.ibm.com/community/user/discussion/indicator-constraints).
- `Pwl`: the CPLEX section described in [Piecewise linear (PWL) constraints in LP file format](https://www.ibm.com/docs/en/icos/22.1.1?topic=lffar-piecewise-linear-pwl-constraints-in-lp-file-format). It is not Gurobi's `PWLObj`, nor its `PWL` function.
- One-word headers unknown to lp_parser_rs (`Pwl`, `PWLObj`, `gencons`, `g.c.`) are keywords only alone on their line and before an entry: a line that opens with a name and then `:` or `=`. Anywhere else they are ordinary names, so an empty section of theirs is an error.
- Laziness level: only before a named constraint, or at the end of the section. In `Lazy Constraints 2` followed by an unnamed `x + y <= 3`, the `2` is read as the coefficient of `x`, as lp_parser_rs reads it.
- `==`, `3 * x` and repeated signs: the grammar documented at the top of the HiGHS [LpReader.cpp](https://github.com/ERGO-Code/HiGHS/blob/HEAD/highs/io/LpReader.cpp). HiGHS reports indicator constraints as unsupported.
- `subj to`: the [Mosek LP file format](https://docs.mosek.com/latest/capi/lp-format.html).
- Multi-objective attributes: `Priority`, `Weight`, `AbsTol`, `RelTol`, each optional.
- Operators: lp_parser_rs's lexer documents that CPLEX accepts `=<` and `=>`.

## Constructs not supported

- Indicator `<-`: no LP format documentation or solver output found that uses it.
- Gurobi `Scenario` sections: an empty `Scenario s1` cannot be told from the two names `scenario` and `s1` listed in a variable section.
- A file without an objective section, which Gurobi allows. lp_parser_rs requires the sense.
- The HiGHS header `st.` and numeric constraint names (`100: x <= 1`), and empty quadratic blocks.
- Names with `"`, `/` or a backquote, which CPLEX or Mosek allow. Names follow the lp_parser_rs lexer.
- General constraints written without blanks around `(`, `)` and `,`. They are name characters, and Gurobi requires the blanks too. Breakpoints such as `(1,2)` need none.
- Writing general constraints: lp_parser_rs's writer returns an error. Writing multi-objective models also returns an error, unless `allow_multiple_objectives` is set, which keeps only the first objective. The grammar parses both forms.
- Other dialect-specific sections, such as those of Xpress, are not in the grammar and produce `ERROR` nodes.

## Semantic checks

The grammar accepts these forms and lp_parser_rs rejects them, like every construct marked *no* for it above. A file can parse cleanly here and still be rejected by lp_parser_rs.

- A quadratic term's exponent other than `2`.
- A quadratic objective without `/ 2`. A quadratic constraint with `/ 2`.
- A ranged constraint whose two operators point different ways.
- An indicator value other than `0` or `1`.
- An SOS type other than `S1` or `S2`, including the unnamed form.
- A general-constraint function outside `MAX`, `MIN`, `ABS`, `AND`, `OR`.
- An unknown multi-objective attribute name.

## Deliberately out of scope

These are not planned for `tree-sitter-lp`:

- Dialect validation. Deferred: the grammar stays permissive, and the semantic checks above belong to lp_parser_rs.
- Go and C bindings. `tree-sitter.json` enables only Rust, Node and Python.
- A standalone playground. Use `tree-sitter playground` with the WebAssembly build.
- An LSP, formatter or VS Code extension. These live in lp-lsp, from lp_parser_rs. See [editor-integration.md](editor-integration.md).

## Solver documentation

- CPLEX: [LP file format: algebraic representation](https://www.ibm.com/docs/en/icos/22.1.2?topic=cplex-lp-file-format-algebraic-representation), with its pages on [constraints](https://www.ibm.com/docs/en/icos/22.1.2?topic=representation-constraints-in-lp-file-format), [MIP features](https://www.ibm.com/docs/en/icos/22.1.2?topic=representation-mip-features-in-lp-file-format) and [PWL constraints](https://www.ibm.com/docs/en/icos/22.1.1?topic=lffar-piecewise-linear-pwl-constraints-in-lp-file-format).
- Gurobi: [model file formats, LP format](https://docs.gurobi.com/projects/optimizer/en/current/reference/fileformats/modelformats.html).
- HiGHS: [LpReader.cpp](https://github.com/ERGO-Code/HiGHS/blob/HEAD/highs/io/LpReader.cpp), whose header comment gives the grammar.
- Mosek: [the LP file format](https://docs.mosek.com/latest/capi/lp-format.html).

FICO Xpress: its LP format page could not be read when this page was written, so nothing here rests on it.

## Evidence

- `npm test` runs the corpus in `test/corpus/` (bounds, comments, constraints, numbers, objectives, ranged, sense, SOS and variable types, among others).
- `cargo test` runs a differential test against lp_parser_rs over generated files. Whenever lp_parser_rs accepts a file, the tree must have no errors and describe the same model.
- `test/corpus/solver_extensions.txt` covers the constructs lp_parser_rs does not read. Its examples are hand-written, after the documentation above; none is solver output.
- The generated corpus and the differential test do not use solver-written files. Fixtures written in the style of CPLEX, Gurobi, HiGHS and PuLP output are needed before those columns can be marked *yes*. Until they exist, those columns stay *unverified*.
