# Docket grammar and behavior

**Proposed version 1 · 18 December 2026**

The owner chose Verity's own language. This specification defines the complete first authoring surface for review. The [walkthrough](DOCKET_AUTHORING_2026-12-18.md) shows what a person types. The [sequence](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md) separates syntax trials from production integration. The [D11 numeric subset](D11_NATIVE_DOCKET_2026-12-18.md) already works for individual assets. [D12](D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md) consumes its values without adding syntax. The full version 1 proposal has no script runtime, storage commitment or automatic migration.

See the [page design proposal](DOCKET_PAGE_DESIGN_2026-12-18.md) for spelling, unit, relationship and lock trials. Its examples extend this grammar for discussion only.

## Entry points

| Editor context | Start rule | Effect of acceptance |
|---|---|---|
| New docket or complete source | `docket` | Create a private draft or reconcile with the selected docket at its opening revision. |
| Selection or property | `fragment` or `expression` | Restrict writes to the visible selection. Preserve all omitted objects and fields. |
| Story paragraph | `prose` | Edit literal words and explicit inline inserts. Visual typing escapes delimiters. |
| Equation or formula field | `math` or `expression` | Parse display notation or a typed expression according to the field. |
| Script editor or command preview | `script` or `action` | Store inert source or preview one requested action. Running requires a separate explicit command. |

Plain paragraph editing requires no source syntax. The editor supplies the dialect, entry point, selected IDs, original source map and base revision. Use explicit format metadata for exchange. Never guess from the opening word, run pasted content or try a more permissive grammar after an error. Consume the entire input. Unrecognized or unsupported constructs fail with a location and preserve the draft.

**Compatibility.** Keep the [original parser](../../crates/studio/src/code/parse.rs) and [writer](../../crates/studio/src/code.rs) as the version 0 authority. Accept both compact `first_number` and expanded nine-field headers in their existing order there. Respect read-only existing sizes, omitted-page checks and the 72-point versus raw-grid distinction. Version 1 uses the expanded settings with optional fields, a scoped edit contract and explicit deletion through the existing reviewed controls. Preserve original notation, pagination, fallback rendition and unknown data on open. Conversion is a separate preview and reversible change. An old unsupported construct remains protected with a diagnostic.

## Reading the rules

One production per line. Double quotes denote literal tokens. Spaces separate symbols. `|` lists alternatives. Parentheses group. Postfix `?`, `*` and `+` mean optional, zero or more, and one or more. Uppercase symbols are lexical tokens. A start rule succeeds only if it consumes the input. Field order is free inside property blocks. A duplicate property is an error at both uses, except for distinct additional graph series, separate table merges and ordered drawing transforms. Order of paragraphs, rows, drawing operations and commands matters.

- Read UTF-8. Keep byte spans in the original source, one-based line and Unicode scalar column, and a mapping to the selection. CRLF counts as one break. Ignore whitespace and `//` through end of line between normal tokens. Inside quoted strings and prose the characters are literal. No line terminators are required. Read the longest complete token. Separate adjacent words with whitespace. Delimiters can touch words.
- Keywords are lowercase, case-sensitive, matched as complete words. `NAME` begins with a Unicode letter and continues with letters, marks, decimal digits or underscore. Grammar keywords have priority in their own positions. Local names cannot shadow keywords, built-ins or other live locals. A field or column name can be a keyword in a name position. Within normal tokens prefer a complete keyword or identifier, except that an integer may touch a length suffix. Names compare exactly. Do not silently normalize distinct names. Human titles and arbitrary labels use `STRING`.
- `HANDLE` is `@` then a name, optionally followed by hyphen-separated names, with no spaces. Thus `a-b` is subtraction and `@load-cases` is one name. Write `@a - @b` for subtraction. `ID` is `#`, a kind tag and a canonical unsigned decimal ID, with no spaces. Tags are `d` docket, `p` page, `fmt` working format, `s` style, `v` value or formula, `t` story, `f` frame, `o` other object, `r` row, `c` column and `u` occurrence. Validate kind, live membership, ownership and the Document identity limit. IDs refer to existing objects only. New identities come from Document.
- `INT` is one or more ASCII digits. `DEC` is digits, a dot, then digits. The sign is a separate operator. No thousands separator, exponent literal or localized punctuation in source. Preserve decimal places. Reject unrepresentable inputs. Lengths use `pt`, `mm` or `in` attached or spaced. The length field alone may trim trailing zeros before the existing conversion. `COLOR` is `#` followed by six hexadecimal digits in a color position. In an identity position the kind tag wins.
- `STRING` uses double quotes. Escape a quote, backslash, newline, carriage return or tab with `\"`, `\\`, `\n`, `\r` or `\t`. Reject other escapes and bare control characters. `WORDS` is a nonempty run of literal prose including spaces and line breaks except unescaped `[ ] { } \`. Escape any of those five with a backslash. Enter prose after a paragraph or inline text opener, return to normal tokens inside braces, and resume prose at the matching close. At the `prose` entry there are no outer brackets. Empty fields are allowed while drafting.

## Document and presentation

```ebnf
docket = "docket" binding? STRING "{" item* "}"
fragment = item+
item = settings | style | page | story | value | formula | function | script | object
binding = ID HANDLE? | HANDLE
ref = HANDLE | ID
number = INT | DEC
length = number ("pt" | "mm" | "in")
distance = "-"? length
point = "(" distance "," distance ")"
extent = "(" length "," length ")"
color = COLOR | "rgb" "(" INT "," INT "," INT ")" | "cmyk" "(" number "," number "," number "," number ")"
settings = "settings" "{" policy+ "}"
policy = "facing" ":" ("single" | "first-left" | "first-right") | "numbering" ":" ("continue" | "restart" | INT) | "number_style" ":" ("inherit" | "decimal" | "lower-roman" | "upper-roman" | "lower-alpha" | "upper-alpha") | "opening_page" ":" ("inherit" | "next" | "left" | "right") | "folio_visibility" ":" ("inherit" | "show" | "hide" | "suppress-opening") | "overflow" ":" ("inherit" | "manual" | "automatic") | "contraction" ":" ("inherit" | "retain" | "remove") | ("opening_format" | "continuation_format") ":" ("inherit" | ref)
style = "style" binding "{" styleField+ "}"
styleField = "font" ":" STRING | ("size" | "leading") ":" length | ("space_before" | "space_after" | "indent") ":" distance | "weight" ":" ("normal" | "bold" | INT) | "slant" ":" ("upright" | "italic") | "align" ":" ("start" | "center" | "end" | "justify") | "color" ":" color | "language" ":" STRING | "keep_next" ":" boolean
page = "page" binding? "{" (pageField | frame | object)* "}"
pageField = "size" ":" length "x" length | ("margin" | "gutter") ":" length | "columns" ":" INT | "format" ":" ("none" | ref)
frame = "frame" binding? position "{" "story" ":" ref ("next" ":" ref)? "}"
position = "at" point "size" extent
using = "using" ref
story = "story" binding? "{" block* "}"
block = paragraph | object
paragraph = ("heading" | "text" | "caption" | "footnote") binding? using? body
body = "[" prose "]"
prose = (WORDS | "{" inline "}")*
inline = ref precision? | ("number" | "page" | "equation" | "note") ref | ("strong" | "emphasis") body | "style" ref body | "math" "[" math "]"
precision = "to" INT ("places" | "significant" "figures") direction?
direction = "nearest" | "up" | "down"
object = callout | code | equation | table | graph | figure | drawing
callout = "callout" binding? position? using? body
code = "code" binding? position? using? STRING
figure = "figure" binding? position? "{" "asset" ":" STRING "description" ":" STRING ("caption" ":" ref)? "}"
```

**Identity and edits.** Collect declarations first. Resolve forward references in the current docket, then the enclosing project's visible shared names. Refuse duplicates or ambiguity and offer choices with locations. A display name can change while the stored link stays fixed. Keep each use's own ID, style and precision. In a selection, recover identity from its source map. For a portable complete projection emit stable IDs alongside optional handles and preserve identity metadata for nested cells, inline uses and unrepresented fields. For an existing object without an explicit ID, a missing or mismatched map requires explicit reconciliation. Refuse attempts to steal identities. Copy assigns fresh IDs and remaps internal links. Show external links for confirmation. Never retarget by spelling, ordinal or byte position after acceptance.

**Layout.** Allow one settings block. New pages inherit the selected project defaults. Show resolved defaults in the preview. On a new empty docket with no page, use one default page and flow unframed content in source order. Page objects use an explicit position or the next flow slot. A story's objects flow with the story and cannot take page coordinates. Frame chains stay inside one docket, have one head per story, no cycles and no shared tail. Validate page fields against Document. Use positive sizes and columns, nonnegative margins and gutters, positive remaining width, signed offsets and indents, whole RGB channels 0–255 and CMYK fractions 0–1. Resolve physical sizes through Numbers with the existing typed-length rounding. Keep relative shares distinct from lengths. An unavailable font, missing asset, unsupported field or impossible final placement needs a visible decision before writing.

**Text.** A bare reference inside prose shows a value. Other inserts resolve a typed target and render its number, settled folio, equation or footnote. Numbering follows reading order. Preserve inline source ranges through reflow. A figure names a project asset, never an arbitrary path to open. Its description is required. A literal code block never expands references or runs.

## Values, formulas and shared expressions

```ebnf
value = "value" binding "=" literal unit?
literal = "-"? number | STRING | boolean | "blank" | "date" "(" STRING ")"
boolean = "true" | "false"
unit = "[" unitTerm (("*" | "/") unitTerm)* "]"
unitTerm = NAME ("^" "-"? INT | "²" | "³")?
formula = "formula" binding unit? "=" expression
function = "function" binding "(" names? ")" "=" expression
names = NAME ("," NAME)*
expression = disjunction
disjunction = conjunction ("or" conjunction)*
conjunction = negation ("and" negation)*
negation = "not" negation | comparison
comparison = sum (relation sum)?
relation = "=" | "!=" | "<" | "<=" | ">" | ">="
sum = product (("+" | "-") product)*
product = unary (("*" | "/") unary)*
unary = ("+" | "-") unary | power
power = primary ("^" unary)?
primary = atom ("." NAME)*
atom = number | STRING | boolean | "blank" | ref | NAME | call | "(" expression ")"
call = (NAME | ref) "(" arguments? ")"
arguments = expression ("," expression)*
```

**Binding.** Match a call before a bare name when followed by `(`. Names denote locals, parameters and the built-ins below. Named document inputs and pure functions use `@` or their stable ID. A computed value can depend on later declarations. A script local cannot escape into a saved formula. Resolve names, arity, types, units and the entire dependency graph before evaluation. Reject recursion and cycles with the full chain of affected names. Page numbers, positions, script effects and reader inputs cannot feed authoring formulas. Cache by revision and dependencies. Styling can reuse the exact answer. Start with full recalculation as a control.

**Operators.** Tightest first are lookup and calls, power (right associative), unary signs, multiplication and division, addition and subtraction, one comparison, `not`, `and`, `or`. Thus `-2^2` means `-(2^2)`. Use parentheses to group. Remaining repetitions associate left. Juxtaposition has no computational meaning. Require booleans for logic and evaluate logical operands left to right with short circuit. Compare like types only. Order numbers by amount and dates chronologically. Text and booleans support equality and inequality only. Never coerce text, blank or an error into a number.

**Numbers.** Use [C1–C4](../BUILD_GUIDE.md#12-values-and-code) and N1–N8. Whole numbers and ratios stay exact. Keep decimal digits and places, including trailing zeros. Exact decimal sums and products retain places under N8. Whole division and other nondecimal division produce reduced ratios. Use an explicit `ratio(decimal)` for mixed decimal and ratio work or decimal division. Powers take bounded whole exponents, with negative exponents requiring an exact reciprocal. Diagnose division by zero, zero to zero, range and precision failures at the offending operation. A stored formula's type must stay compatible with its declared target. Apply a requested formula rounding once. Display rounding affects one occurrence only, defaulting to the authored spelling or exact fraction when unspecified. Record each loss with its own cause, direction and step. Explicit precision without a direction requests nearest with halves away from zero. No implicit rounding to fit.

**Data units.** Version 1 proposes a small checked vocabulary for the pressure trial. `m`, `s` and `kg` are base labels. `Pa` expands to `kg/m/s^2`. Superscripts ² and ³ mean powers two and three. Product and division combine signed unit powers left to right. Like quantities are required for comparison, addition and subtraction. A declared result unit checks the inferred unit. It never relabels an incompatible result. Untagged literal cells and manual scalar replacements inherit the declared field unit. Existing referenced values must already match. Keep other unit labels opaque and require exact matches. Any further dimensional arithmetic or automatic conversion needs a separate decision under [Document decision 19](../briefs/DOCUMENT_BRIEF.md). Page lengths use the physical length reader separately.

| Built-in | Contract |
|---|---|
| `ratio(x)`, `round(x, places, direction)` | Convert a representable numeric amount exactly to a ratio, or request a decimal with 0–18 places. Direction is the literal `"nearest"`, `"up"` or `"down"`. Preserve units. |
| `abs(x)`, `choose(test, yes, no)` | Absolute numeric amount. Choose checks both branch types and evaluates only the selected branch. |
| `sum(series)`, `min(series)`, `max(series)`, `average(series)` | Require a nonempty numeric series of compatible units. Reject blanks and errors with their source IDs. Use exact division of the sum for the average. |
| `count(series)`, `at(series, index)` | Count entries including blanks, or return a one-based entry. Reject a missing index. A series is an ordered snapshot with source IDs. |
| `date("2026-12-18")` | Require a valid Gregorian calendar date in the displayed year-month-day form. No clock access. |

This is a closed set of callable names plus declared pure functions. Type-check every use and refuse unknown names. A function returns one expression and has no side effects. Keep legacy D9 grid formulas under their own evaluator during compatibility work. Trigonometry and numerical roots retain their earlier restrictions. Mathematical typesetting can display both.

## Tables, graphs and drawing

```ebnf
table = "table" binding? position? "{" "columns" "[" column ("," column)* "]" tableField* row* "}"
column = ID? NAME unit? ("width" (length | number "share"))?
tableField = "repeat_header" ":" boolean | "header" ":" boolean | "border" ":" length | "padding" ":" length | "fill" ":" color | "merge" cell "through" cell
row = "row" binding? cells
cells = "[" entry ("," entry)* "]"
entry = "="? expression | "math" "[" math "]"
cell = ref "." NAME
graph = "graph" binding? position? "{" graphField+ "}"
graphField = "type" ":" ("line" | "bar" | "scatter") | "data" ":" ref | ("x" | "y") ":" NAME | ("width" | "height") ":" length | ("title" | "description") ":" STRING | "grid" ":" boolean | "series" ":" NAME
drawing = "drawing" binding? position? "{" mark+ "}"
mark = "line" point "to" point paint* | "rectangle" point extent paint* | "circle" point "radius" length paint* | "path" point segment+ "close"? paint* | "label" point using? body
segment = "to" point | "curve" point point "to" point
paint = ("fill" | "stroke") color | "width" length | "rotate" "-"? number "deg" | "scale" number | "move" point
```

**Grid.** Require unique column names, a stable identity for each row, column and cell, and one entry per column including explicit blanks. A row name identifies its cells, so `@sample.speed` resolves one amount. `@results.speed` resolves the ordered series. Cell addresses in a grid editor are temporary labels resolved to identities on acceptance. Any expression in a declared row is live. A leading `=` is an optional spreadsheet cue. A quoted `"=1+2"` is text. Merges use inclusive rectangular endpoints in the same table, preserve covered identities and refuse overlap or hidden nonblank data. Repeat a visible header only. Fixed columns consume their lengths before positive shares split the remainder. Refuse a negative remainder. Existing imports, continuation frames and unsupported features keep their source and diagnostics.

**Graph.** Require one data table, x and y column, graph kind, title and description. Each additional `series` names another distinct y column. Validate lengths and units against the same table revision. Line and scatter use numeric x positions. Bars use categories in row order. Reject absent, mixed or invalid coordinates and identify the cell. A graph point carries the contributing identities. Default grid is off. In a frame, omit width and height to inherit available bounds. An explicit position already supplies both dimensions. Preserve table headers and actual values in reading order for export.

**Drawing.** Points are local to the enclosing frame. Every size and radius must be positive. Use positive stroke widths and scales. A curve takes two controls and an endpoint. One fill, stroke and stroke width per mark, followed by transformations in written order about the local origin. Reject a fill on a line and a width with no stroke. Resolve missing paint from the project style. Preserve editable geometry, label ranges and the original representation. Check transforms against the existing shape rules before accepting changes.

## Mathematical notation

```ebnf
equation = "equation" binding? position? "[" math "]"
math = mathSum (mathRelation mathSum)*
mathRelation = relation | "≈" | "≤" | "≥" | "≠" | "→"
mathSum = ("+" | "-")? mathTerm (("+" | "-") mathTerm)*
mathTerm = mathFactor (("*" | "/" | "×" | "·")? mathFactor)*
mathFactor = mathAtom (("_" mathArg ("^" mathArg)?) | ("^" mathArg ("_" mathArg)?))?
mathArg = mathAtom | "{" math "}"
mathAtom = number | SYMBOL | STRING | "(" math ")" | "sqrt" "(" math ")" | "root" "(" math "," math ")" | "frac" "(" math "," math ")" | ("sum" | "integral") "(" math "," math "," math ")" | ("matrix" | "cases") "(" mathRow (";" mathRow)* ")"
mathRow = math ("," math)*
```

Inside math, `SYMBOL` is a run of Unicode letters and marks excluding the reserved constructor names, or one mathematical symbol other than a delimiter or operator above. An underscore starts a subscript here. Whitespace separates adjacent symbols. `rho` and `ρ` select the same glyph name while preserving the spelling. Juxtaposition groups factors. Slash builds a fraction at product precedence from left to right. Use parentheses or `frac` for a multi-term denominator. Each base has at most one subscript and one superscript. Group compound scripts with braces. Named roots take index then radicand. Sums and integrals take lower limit, upper limit and body. Matrices must be rectangular. Each cases row requires a result and a condition. Quoted text is upright literal text. Preserve the source, notation version, atom ranges and accessible reading. Refuse unsupported constructs at their source. These productions never execute an expression.

## Verity scripts

```ebnf
script = "script" STRING "{" input* action+ "}"
input = "input" NAME "as" inputType
inputType = "figures" | "story" | "style" | "table" | "value" | "number" | "text" | "boolean"
action = caption | assign | appendRow | local | conditional | iteration | message
caption = "caption" targets "in" target "with" target "labeled" (STRING | NAME)
targets = "selected" "figures" | target
target = ref | NAME
assign = "set" target ("." NAME)? "to" expression unit?
appendRow = "add" "row" cells "to" target
local = "let" NAME "=" expression
conditional = "if" expression actions ("else" actions)?
iteration = "for" "each" NAME ("in" targets | "from" expression "to" expression) actions
actions = "{" action+ "}"
message = "say" expression
```

**Input meanings.** `figures` supplies an ordered list of figure IDs. `story` and `table` identify those objects. `style` resolves an existing style by name. `value` identifies a document value. A `number`, `text` or `boolean` supplies an immutable scalar. A table iterates over rows, a column expression yields an ordered series, and a figure list iterates over figure IDs. A local bound to a row can read its named columns. Resolve `selected figures` once at the start and show the resulting IDs before running.

**Names and control flow.** Scripts have distinct quoted titles per docket. Resolve inputs from explicit CLI arguments or visible Run fields. Require every declared input exactly once, in the declared type. No hidden document, selection or fallback target. The selection shorthand captures a visible ordered list at preview. Locals are immutable, available only after declaration in the current block and children. Check both conditional branches and execute only the chosen one. Iteration reads a fixed list in order or both whole endpoints of an ascending inclusive range evaluated once. Reject reversed ranges. No jumps, unbounded repetition, recursion or nested script calls. `say` returns a plain preview message.

**Actions.** The step 5 pilot enables inputs and `caption` first. The other actions follow the [staged plan](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md). Check availability before running anything. Only `set`, `add row` and `caption` may propose changes. Set an editable value or a row's named input cell. Never overwrite a computed field or change its type. Row entries in scripts evaluate to snapshots at that step. Append at the end with fresh IDs. Read subsequent expressions from the private trial. No arbitrary object methods, save, Undo, filesystem, network, clock or implicit access to other projects. A future runtime or grant needs its own decision.

**Caption contract.** Resolve the four inputs of [Cap 1–7](../briefs/SCRIPT_HOST_BRIEF.md#38-the-first-script-decision-13-c5) before any change. Verify 1–10,000 distinct eligible figures present in the reading order, one destination story, one style and a label of at most 200 Unicode scalar values. Report all faulty inputs together. Process the supplied list in its given order. Skip and report already captioned targets. Append a caption paragraph in the chosen style with the optional label and space, a live figure-number pointer, a full stop and a caption relation. No stored ordinal. No duplicate captions on repeat. No change to page objects, styles or reading order.

**Script source.** Keep the readable source separately from run records, with a version and a fingerprint for review. Accepting a script declaration stores its definition. Executing it is a separate action. The journal of a run describes the accepted effects and identifying inputs. It never needs executable code to reconstruct the result. Do not permit direct script access to layout pending the script host brief's decision 17.

**Run limits.** For the prototype, propose at most 1,000 expression parts per formula, 64 nested constructs, 10,000 total iterations and 100,000 expanded command members per run. Check aggregate work across nested loops and function calls, including expression evaluation and output growth. Bound source, memory, host calls and messages before enabling a runtime. Require cancellation, reproducible diagnostics and an exhausted-budget test before release. The host brief's remaining limits and runtime are open.

## Review, failure and round trips

1. Parse to source ranges. Collect names, resolve IDs, check scope, value types, units, permissions, layout availability and limits. Keep stable reason codes separate from plain messages and suggested corrections. Never guess at a missing reference.
2. Evaluate against a private revision. Preview the changed objects and dependents, affected pages, fit, losses and errors. The user can compare the result with the opening state. A draft cannot run a declared script by being opened, pasted, formatted or exported.
3. On explicit acceptance, Door rechecks the base, selection dependencies, inputs and final placement. Record one grouped change with actor and inputs. Rejection, no-op, stale base, failed command, missing runtime, cancellation or late placement failure leaves the journal and assets unchanged. An Undo restores the prior content and links. Reopening and Redo use records without executing source.
4. Keep formula results derivable, authored precision independent from display and the published reading edition useful without scripts. Preserve unknown and legacy content through other edits. A change in unsupported content requires an explicit compatible reader.
5. Write a deterministic expanded source from the checked model with fixed property order, quoted names, stable IDs, original notation and decimal places. In the editing session retain comments and unchanged spelling through range edits. An explicit reformat previews any lost trivia. Check semantic equivalence, identities, errors, carets, source spans and history against visual operations. Include independent expected results because a reader and writer can share the same mistake.

## Required negative cases

| Invalid input or action | Required result |
|---|---|
| `text [A {strong [word]}`, unclosed string, malformed escape, or unexpected trailing input | Point to the opener or offending token and consume no partial command. |
| `@load-cases`, `a-b`, `@a - @b`, `x_i` in math | One handle, two subtractions and one subscript respectively. Include these positive controls beside malformed names. |
| Duplicate handles, foreign IDs, wrong target kind, stale draft or ambiguous copy | Identify conflicting sources or the changed base. Offer a fresh preview. |
| `1..2mm`, `0pt` page width, extra column, duplicate graph field, unsupported function or missing font | Report the field, value and accepted form. Preserve other draft edits. |
| Cycle in an unused branch, zero divisor, mismatched quantities, missing result or incompatible unit | Show the affected inputs. Never substitute zero, a blank, previous chart data or a converted unit. |
| Script tries to write a formula, repeats an ID, exceeds a bound or fails on the last row | No partial effects. Include the action, target and reason. |
| Opening a source with an omitted sibling or a literal script example | No deletion and no execution. Check a legacy full-docket removal separately. |
