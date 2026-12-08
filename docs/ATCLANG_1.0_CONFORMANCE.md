# ATCLang 1.0.0 Conformance Plan

This plan defines the evidence required before ATCLang can receive a 1.0.0 production GO decision.

## Required vectors

1. **Lexical:** every normative token, keyword, literal and malformed lexical form.
2. **Parser:** every grammar production and precedence rule, including negative cases.
3. **Semantics:** every SEM rule, scope rule, type rule, invalid program and diagnostic.
4. **IR:** canonical representation for equivalent source constructs.
5. **Bytecode:** opcode encoding, operand encoding, constant pools, jumps and ABI.
6. **Determinism:** identical source/configuration produces identical canonical output.
7. **ATVM:** identical bytecode/state/transaction produces identical execution result and state transition.
8. **Stdlib:** deterministic behavior and API/ABI vectors for all standard modules.
9. **Negative:** malformed source, invalid AST, malformed bytecode and resource-limit cases.
10. **Differential:** Python reference tooling versus the canonical implementation.

## 1.0 acceptance criteria

A conformance suite is PASS only when all mandatory vectors pass on the supported release matrix, no known P0/P1 discrepancy remains, and the resulting evidence is committed or attached to a reproducible CI run.

A passing parser or semantic suite alone is insufficient for 1.0.0.

## Known specification hygiene checks

The normative language specification must be checked against the implementation before release. In particular, grammar spelling, AST inventory counts, token/type inventories and generated registry data must be validated automatically so documentation cannot silently drift from code.

---

## Baseline inventory — 2026-12-08

Machine-readable coverage report: `specs/conformance/g3-coverage-2026-12-08.json`.

**Audit base:** `a796cea84051828facc93f3fa1d23372302a5a13`  
**Classification:** G3 = PARTIAL / OPEN. This inventory is a source-level gap analysis, not a conformance pass.

### Exact source evidence

| Artifact | Blob SHA |
|---|---|
| `specs/language/SPEC.md` | `39e6169560c19c36161ffd7876b01b86929dd174` |
| `specs/language/registry.json` | `b6f6151f890e38f7b6f14f192674651fc4de9e8b` |
| `crates/atc-core/src/lexer.rs` | `eb196f33d7208c1a2a121ea09d4299264d994c3e` |
| `crates/atc-core/src/parser.rs` | `50e6ff7f1c9db8de214b9bf5155368b516c920bc` |
| `crates/atc-core/src/ast.rs` | `71190f40b7a245f76b5fd5cd0f60bae0166cb306` |
| `crates/atc-core/src/lower.rs` | `f686ee93ad216cbdf5511cb1952c9aa35c9c5fe7` |
| `crates/atc-core/src/lib.rs` | `b10786e8b26597dda844575ff1083a9492e82ce1` |
| `crates/atc-core/tests/run.rs` | `d4e758b4213ca433778d2d076915459cc563b6e9` |

### 1. Normative inventory versus Rust implementation

The normative registry contains 63 token kinds, 76 keywords, 84 type names, 31 ATC namespaces, 28 parser productions, 49 AST node kinds, 13 builtins, 9 standard-library modules, 14 standard-library classes and 45 compile-error/diagnostic entries.

The Rust lexer defines 48 enum variants. This is not a one-to-one token mapping: several normative categories are represented by generic `Ident` or selected keyword variants, while other normative tokens have no Rust token representation. A count comparison alone is therefore not a conformance metric.

#### 1.1 Token coverage

| Normative token(s) | Rust representation | Status |
|---|---|---|
| `INT` | `Token::Int(u128)` | IMPLEMENTED; lowering only accepts values within the current i64 execution range |
| `STRING` | `Token::String` | PARTIAL; lexed and parsed, rejected by current i64 lowering |
| `IDENT` | `Token::Ident` | IMPLEMENTED for current identifier subset |
| `KEYWORD` | Dedicated variants for selected words | PARTIAL; not the 76-keyword normative inventory |
| `EQ`, `ASSIGN` | `Token::Assign` for the single `=` spelling | PARTIAL; the normative registry distinguishes both token IDs, but the Rust lexer has only one token variant for `=`; the exact normative mapping must be resolved |
| `EQEQ`, `NEQ`, `LT`, `GT`, `LTE`, `GTE` | `Eq`, `NotEq`, `Lt`, `Gt`, `LtEq`, `GtEq` | IMPLEMENTED for the current comparison subset |
| `PLUS`, `MINUS`, `STAR`, `SLASH`, `PERCENT` | Matching variants | PARTIAL; `%` tokenizes but is rejected by current parser/lowering execution subset |
| `ARROW`, `AMP`, `PIPE`, `AT`, `QUESTION`, `DOT`, delimiters and separators | Matching variants | PARTIAL; some are only retained for declaration metadata, not executable syntax |
| `FLOAT`, `BOOL`, `HEX_INT`, `OCTAL_INT`, `BIN_INT`, `BYTES_LIT`, `ATC_STD` | No dedicated Rust token variant | MISSING as distinct normative lexical forms |
| `STARSTAR`, `PLUSEQ`, `MINUSEQ`, `STAREQ`, `SLASHEQ` | No matching Rust operator variants | MISSING |
| `CARET`, `TILDE`, `LSHIFT`, `RSHIFT`, `AND`, `OR`, `NOT` | No matching Rust operator variants | MISSING |
| `FAT_ARROW`, `DCOLON`, `DOTDOT`, `DOTDOTEQ`, `HASH`, `UNDERSCORE` | No matching Rust token variants | MISSING as distinct tokens |
| `NEWLINE`, `INDENT`, `DEDENT` | Whitespace is discarded by the Rust lexer | MISSING; normative indentation-sensitive grammar is not represented |
| `COMMENT` | Rust consumes `//` comments as trivia | MISSING; normative ATCLang comments use `#` to end of line, which the Rust lexer does not recognize |
| `EOF` | `Token::Eof` | IMPLEMENTED |

The Rust lexer currently recognizes only a limited keyword subset: `let`, `const`, `return`, `fn`, `if`, `else`, `while`, `contract`, `state`, `function`, `capability`, `policy`, `require`, `use`, `struct` and `enum`. The complete normative keyword/type/namespace inventories are not implemented as equivalent lexical and semantic registries.

### 2. Parser-production coverage

The normative registry lists 28 productions. Status below is based on the Rust parser methods and executable lowering path, not on documentation claims.

| Normative production | Rust status | Finding |
|---|---|---|
| `parse_addition` | IMPLEMENTED | `addition()` handles `+` and `-` |
| `parse_block` | PARTIAL | Rust parser uses brace-delimited blocks; normative grammar requires NEWLINE/INDENT/DEDENT |
| `parse_class` | MISSING | No Rust class parser/AST |
| `parse_comparison` | IMPLEMENTED | Six comparison operators |
| `parse_contract` | PARTIAL | Contract body retained as opaque balanced tokens; no contract semantics or lowering |
| `parse_emit` | MISSING | No executable emit parser/AST |
| `parse_enum` | PARTIAL | Enum names/variants retained as declaration metadata only |
| `parse_expr` | PARTIAL | Arithmetic/comparison/call subset; no logical, collection, cast, range or conditional expressions |
| `parse_for` | MISSING | No `for` token/statement implementation |
| `parse_function` | PARTIAL | Ordinary typed function subset; selected unsupported native signatures are preserved as opaque tokens |
| `parse_if` | PARTIAL | if/else and nested else-if exist, but block syntax differs from normative indentation grammar |
| `parse_let` | PARTIAL | let/const with optional type and initializer; no full normative assignment/declaration surface |
| `parse_logical` | MISSING | No logical expression precedence layer |
| `parse_match_expr` | MISSING | No match-expression parser |
| `parse_match_stmt` | MISSING | No match-statement parser |
| `parse_module` | MISSING | No module declaration parser |
| `parse_multiplication` | IMPLEMENTED | `*` and `/`; `%` is not accepted by this layer |
| `parse_param` | PARTIAL | Parameters and textual type hints supported; no full type resolution |
| `parse_postfix` | PARTIAL | Direct function calls only; no complete member/index/slice postfix model |
| `parse_primary` | PARTIAL | Integer, string, identifier and parenthesized expression only |
| `parse_program` | PARTIAL | let/const/fn/use/struct/enum/contract and file annotations; no normative module support |
| `parse_require` | MISSING | Token exists, but no executable require-statement parser |
| `parse_return` | IMPLEMENTED | Return with optional expression in current function subset |
| `parse_statement` | PARTIAL | let/if/while/return/expression; no for/match/emit/break/continue |
| `parse_struct` | PARTIAL | Struct fields/types retained as metadata; not lowered to executable representation |
| `parse_type` | PARTIAL | Simple/generic type text is retained; no canonical type resolution |
| `parse_unary` | PARTIAL | Unary minus only |
| `parse_while` | PARTIAL | while parsing/lowering exists, but block syntax differs from normative indentation grammar |

### 3. AST coverage

The Rust AST has 7 expression variants and 11 statement variants. The normative registry lists 49 AST node kinds.

| Normative AST node | Rust mapping | Status |
|---|---|---|
| `ASTNode` | No explicit common AST base | PARTIAL |
| `Assignment` | None | MISSING |
| `BinaryOp` | `Expr::Binary` | IMPLEMENTED for supported operators |
| `BoolLiteral` | None | MISSING |
| `BreakStatement` | None | MISSING |
| `CastExpr` | None | MISSING |
| `ClassDef` | None | MISSING |
| `ContinueStatement` | None | MISSING |
| `ContractDef` | `Stmt::Contract` | PARTIAL; opaque token body only |
| `DotAccess` | None | MISSING |
| `EmitStatement` | None | MISSING |
| `EnumDef` | `Stmt::Enum` | PARTIAL; declaration metadata only |
| `ErrorDef` | None | MISSING |
| `EventDef` | None | MISSING |
| `ExprStatement` | `Stmt::Expr` | IMPLEMENTED |
| `FloatLiteral` | None | MISSING |
| `ForStatement` | None | MISSING |
| `FunctionCall` | `Expr::Call` | PARTIAL; direct named function calls only in lowering |
| `FunctionDef` | `Stmt::Fn` | PARTIAL; current executable subset |
| `Identifier` | `Expr::Ident` | IMPLEMENTED for current scope/local model |
| `IfStatement` | `Stmt::If` | IMPLEMENTED |
| `ImportStatement` | `Stmt::Use` | PARTIAL; metadata only |
| `IndexAccess` | None | MISSING |
| `IntLiteral` | `Expr::Int`, `Expr::BigInt` | PARTIAL; BigInt is parsed but rejected by i64 lowering |
| `LambdaExpr` | None | MISSING |
| `LetStatement` | `Stmt::Let` | PARTIAL; initialized local bindings only |
| `ListLiteral` | None | MISSING |
| `MapLiteral` | None | MISSING |
| `MatchStatement` | None | MISSING |
| `NamespaceAccess` | None | MISSING |
| `NullLiteral` | None | MISSING |
| `Parameter` | `Param` | PARTIAL; type hint is textual |
| `Program` | `Program` | IMPLEMENTED for current top-level subset |
| `RangeExpr` | None | MISSING |
| `RequireStatement` | None | MISSING; contract token preservation is not execution |
| `ReturnStatement` | `Stmt::Return` | IMPLEMENTED |
| `SliceExpr` | None | MISSING |
| `StateField` | None | MISSING; contract body remains opaque |
| `StorageBlock` | None | MISSING |
| `StringLiteral` | `Expr::String` | PARTIAL; parse succeeds, current lowering rejects |
| `StructDef` | `Stmt::Struct` | PARTIAL; metadata only |
| `StructLiteral` | None | MISSING |
| `TernaryExpr` | None | MISSING |
| `TupleExpr` | None | MISSING |
| `TypeAliasDef` | None | MISSING |
| `TypeAnnotation` | `TypeHint` | PARTIAL; textual name, no canonical semantic resolution |
| `UnaryOp` | `Expr::Unary` | PARTIAL; unary minus only |
| `WalletDef` | None | MISSING |
| `WhileStatement` | `Stmt::While` | IMPLEMENTED |

Additional Rust-only AST forms: `Expr::BigInt` and `Stmt::NativeFunction`. The latter is an opaque token-preservation mechanism, not proof of executable native-function support.

### 4. Semantic/type-checking gap

- `crates/atc-core/src/lib.rs` exports lexer, parser, AST, lowering, bytecode, artifact, IR, value and VM modules; it exports no Rust semantic/type-checker module.
- `specs/semantics/SPEC.md` still names `src/atclang/semantics/type_checker.py` as its implementation. The former Python runtime/reference implementation has been removed from the active tree.
- The semantic spec explicitly treats most non-primitive types as `any`. This is not sufficient as a consensus-grade static type model.
- Lowering performs selected structural checks (unknown locals/functions, call arity, unsupported operators and bytecode verification); these checks are not a replacement for the normative SEM rule set.
- The registry contains 13 builtins and 45 diagnostic/error entries. A complete one-to-one mapping from those entries to canonical Rust diagnostics and negative vectors has not been demonstrated.

**Classification:** G2 specification = accepted historical normative document; Rust semantic implementation = BLOCKED / not demonstrated. Do not claim G2 implementation verified.

### 5. Executable lowering boundary

The current lowering implementation accepts only a subset:

- initialized local `let`/ `const` bindings;
- return and expression statements;
- if/else and while;
- integer arithmetic/comparisons supported by ATCB v1;
- direct calls to declared functions with matching argument count.

It rejects or cannot execute:

- contracts (explicit fail-closed gate; contract bodies are opaque tokens);
- strings and integer literals outside i64 execution range;
- unsupported operators and expression forms;
- native-function token-preservation forms;
- struct/enum/import declarations as executable statements;
- for/match/emit/require/break/continue and full standard-library/host operations.

This rejection behavior is a safety property. It is not feature conformance.

### 6. Existing conformance evidence is insufficient for G3

- `specs/conformance/atcb-vm-vectors.json` is `draft`, version `0.1.0`, and currently contains one arithmetic vector.
- `crates/atc-core/differential/corpus/` contains a bounded current-subset corpus; differential success proves parity for those fixtures only.
- The current PR #48 head `709fd29797037aa5823204b8d67dc7a53bec37ca` passed the repository's Rust core, differential, npm, independent audit, determinism, RustSec, CodeQL, governance, dependency-review, quality and Markdown workflows (2026-12-08). These runs validate the changed branch and current subset; they do not establish full normative language conformance.
- `.atc/evidence/evidence.yaml` remains `tests: not_verified`, `security: not_audited`, `conformance: not_verified` on the audited main baseline. Do not promote these fields based solely on the PR's generic CI.

### 7. Remediation sequence

1. Generate a machine-readable token/grammar/AST/type/diagnostic coverage report from the normative registry and Rust source. Add automated drift detection so registry changes cannot silently outrun implementation.
2. Implement the missing G2 semantic/type-checking boundary in Rust, or issue a versioned normative decision that narrows the language surface. Do not use the removed Python reference as a runtime dependency.
3. Close G3 production-by-production with positive, negative and diagnostic vectors; unsupported syntax must remain fail-closed.
4. Only then expand IR, independent bytecode verification, artifact/ABI, ATVM, capability/host, gas/state, fuzzing and cross-component integration gates.

### 8. Acceptance for G3

G3 may be closed only when:

- every normative token, grammar production, AST node, semantic rule, builtin and diagnostic is mapped to an implementation or explicitly excluded by a versioned normative decision;
- all supported forms have positive golden vectors;
- all unsupported/invalid forms have negative vectors and stable diagnostics;
- the full suite runs on the exact candidate SHA and supported toolchain matrix;
- independent review confirms no silent parse-success/compile-loss path;
- exact-SHA CI evidence and artifacts are committed or linked.

Until then: **G3 PARTIAL / OPEN; ATCLang 1.0.0 NO-GO.**
