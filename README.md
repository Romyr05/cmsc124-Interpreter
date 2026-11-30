# Framyr

## Creators

- Renz Fredrick Banas (d3nzus)
- John Romyr Lopez (romyr05)

## Overview

Framyr is an imperative DSL for constructing HTML from GUI components. Programs
execute statements in order, create mutable named bindings with `let`, and update
them with assignment. Expressions compute values, including reusable component
values; statements control effects such as printing, changing a binding, or
emitting an element.

## Host language and build

- Host language: Rust, edition 2024, using the stable toolchain in `rust-toolchain.toml`.
- Prerequisites: Rust/Cargo and Bash; Python 3 for the course test harness.
- Build from the repository root: `./build.sh` (creates `target/release/rust`).
- Run `./build.sh` after source changes; `./run` executes the built binary.

## Running it


| Command | What it does |
|---|---|
| `./run <file>` | Runs a program. Only `print()` and top-level elements produce output; bare expression values are evaluated and discarded. |
| `./run --tokenize <file>` | Prints the token stream. |
| `./run --parse <file>` | Prints the parsed tree. |
| `./run --eval <file>` | Runs a program like `./run <file>`, but also prints each bare expression's value. |
| `./run` | Starts the REPL; bare expression values are printed. |

`render(element, title = ..., lang = ...)` writes a sibling `.html` file named
after the source file and stops interpretation after a successful write. See
[render](#render) below.

File execution and `--eval` check the whole source for scan/parse errors before
running anything. `--parse` also requires valid syntax; `--tokenize` prints tokens
and reports scanner errors without executing the program. The REPL validates each
submitted line before running it and keeps earlier session bindings after errors.


Exit codes: 0 for success, 64 for invalid CLI usage, 65 for scan/parse errors,
70 for runtime errors, and 74 for I/O failures such as a missing input file.
Program output goes to stdout; diagnostics go to stderr.

## File extension

`.fmyr`, matching the `ext` field in each `tests/lab*/manifest.json`.

## Lexical structure




### Keywords

#### Components

The parser recognizes `div`, `text`, `par`, `button`, `box`, `image`, `input`,
`checkbox`, `radio`, `slider`, `dropdown`, `option`, `icon`, `list`, `item`,
`grid`, `row`, `column`, `script`, `style`, and `stylesheet`.

`div`, `text`, `par`, and `button` render normal HTML tags. `box` is a `div` with
`border:1px solid;` as its default style, so a later `border` attribute overrides
it. `image` still emits only its contents; it does not render an `<img>` yet.
`script`, `style`, and `stylesheet` keep their existing raw-source behavior.

| Keyword | Emits | Notes |
|---|---|---|
| `div` | `<div>` | container component, wraps other components |
| `text` | `<h1>` | heading |
| `par` | `<p>` | paragraph |
| `button` | `<button>` | optionally with `on_click` |
| `box` | `<div>` | default `border:1px solid;` |
| `image` | only its contents | image rendering is still planned |
| `input` | `<input>` | void; defaults to `type="text"`; no body |
| `checkbox` | `<input type="checkbox">` | void; no body |
| `radio` | `<input type="radio">` | void; no body |
| `slider` | `<input type="range">` | void; no body |
| `dropdown` | `<select>` | children are normally `option` elements |
| `option` | `<option>` | used inside `dropdown` |
| `icon` | `<span>` | `class="icon icon-<name>"`, optional body |
| `list` | `<ul>` | default `overflow-y:auto;`; children are normally `item` elements |
| `item` | `<li>` | used inside `list` |
| `grid` | `<div>` | default `display:grid;` |
| `row` | `<div>` | default `display:flex;flex-direction:row;` |
| `column` | `<div>` | default `display:flex;flex-direction:column;` |
| `script` | `<script>` | raw JavaScript, moved to the end of `<body>` |
| `style` | `<style>` | raw CSS, collected into `<head>` |
| `stylesheet` | `<style>` | alias for `style` |

`input`, `checkbox`, `radio`, and `slider` are HTML void elements: they take no
`{ ... }` body. `icon` accepts an optional body. The other components require a
body. `option` and `item` are ordinary element keywords, so they can be bound to
variables and reused like any other component.


#### Attributes

These names are reserved attribute keywords. Attributes are evaluated in the
enclosing scope, before the element body runs. Common attributes work on every
ordinary tag component, including `box` and the native components below.
`image` still emits only its contents, so it rejects attributes; `script`,
`style`, and `stylesheet` accept only `src`.

Component-specific options such as `type`, `value`, `name`, `checked`, `min`,
`max`, `step`, `gap`, `columns`, `rows`, `label`, `selected`, `disabled`,
`required`, `readonly`, `multiple`, and `placeholder` are **contextual**: they
are recognized only in attribute position on a component that accepts them. They
remain ordinary variable names everywhere else, so `let name = "user"` and
`input(name = name)` both work. An unknown or unsupported option is a parse error
(exit 65), such as `checked is not supported on input.` Every attribute may
appear at most once per element (`Duplicate attribute 'id'.`, exit 65).

Common attributes:

| Keyword | function |
|---|---|
| `id` | HTML `id` attribute; requires a string, escaped for the attribute
| `class` | HTML `class` attribute; requires a string, escaped for the attribute
| `color` | CSS `color`; requires a string, such as `"blue"` or `"#336699"`
| `align` | CSS `text-align`; one of `start`, `center`, or `end`
| `padding` | CSS `padding`; a number becomes pixels, or a raw CSS string such as `"1rem 2rem"`
| `margin` | CSS `margin`; like `padding`, but a negative number is allowed
| `height` | CSS `height`; a number becomes pixels, or a raw CSS string such as `"50%"`
| `width` | CSS `width`; a number becomes pixels, or a raw CSS string such as `"50%"`
| `border` | CSS `border`; a number means `<n>px solid`, or a raw string such as `"1px dashed red"`
| `on_click` | inline JavaScript click handler, from a string or script component
| `src` | on `script`, `style`, and `stylesheet`: a file whose text is inlined as the element's content

Component options:

| Option | Used on | Value rules |
|---|---|---|
| `type` | `input` | string; defaults to `"text"` |
| `value` | `input`, `checkbox`, `radio`, `slider`, `option` | text; numbers and booleans are written with the normal value rules |
| `placeholder` | `input` | string |
| `name` | `input`, `checkbox`, `radio`, `slider`, `dropdown` | string |
| `checked` | `checkbox`, `radio` | boolean; `true` emits a bare `checked` |
| `disabled` | `input`, `checkbox`, `radio`, `slider`, `dropdown`, `option` | boolean |
| `required` | `input`, `dropdown` | boolean |
| `readonly` | `input` | boolean |
| `multiple` | `dropdown` | boolean |
| `selected` | `option` | boolean |
| `min`, `max`, `step` | `slider` | text or number |
| `columns`, `rows` | `grid` | positive whole number; emits `repeat(n, 1fr)` |
| `gap` | `grid`, `row`, `column` | number becomes pixels, or a raw CSS string |
| `name` | `icon` | string, required |
| `label` | `icon` | string; emits `role="img"` and `aria-label` instead of `aria-hidden` |
| `on_change` | `input`, `checkbox`, `radio`, `slider`, `dropdown` | string or script component; emits `onchange` |

Boolean options require `true` or `false`; any other value is a runtime error.
`columns` and `rows` must be whole numbers of at least 1.

Invalid values are runtime errors (exit 70). A length or border rejects
`NaN`, `inf`, a negative number where CSS does not allow one, and an empty
string. A string value is written as written; it is not parsed or validated as
CSS. Numbers use the normal value-printing rules, so `10` becomes `10px` and
`2.5` becomes `2.5px`.


## Events

`on_click` and `on_change` are implemented as attributes that emit inline
`onclick` and `onchange` handlers. The remaining event handlers are still
planned features.

| Keyword | Function |
|---|---|
| `on_click` | runs JavaScript when the element is clicked; all ordinary tag components |
| `on_change` | runs JavaScript when a form control's value changes; `input`, `checkbox`, `radio`, `slider`, `dropdown` |
| `on_hover` | runs a function on mouse hover (planned) |
| `on_submit` | runs a function on form submission (planned) |
| `on_focus` | runs a function when component gains focus (planned) |
| `on_blur` | runs a function when component loses focus (planned) |

### Operators

| Operators | Category | Operands | Associativity | Precedence (lowest first) |
|---|---|---|---|---|
| `or` | logical | binary | left | 1 |
| `and` | logical | binary | left | 2 |
| `not` | logical | unary | right | 3 |
| `== != < <= > >=` | comparison | binary | left | 4 |
| `+ -` | arithmetic / string concatenation (`+`) | binary | left | 5 |
| `* /` | arithmetic | binary | left | 6 |
| `-` | numeric negation | unary | right | 7 |
| `^` | exponentiation | binary | right | 8 |

`=` belongs to declarations, attributes, and assignment statements. It is not an
expression operator.

### Literals


| Kind | Syntax | Produces |
|---|---|---|
| number | e.g. `42`, `3.14` | Numeric value (int or float, `Token::Number`) |
| string | double-quoted, e.g. `"hello"`; literal newlines allowed; escapes `\"` `\` `
` `	` `\$` are decoded, any other escape is a syntax error (exit 65); `${name}` inserts a variable (see below). Inside a `script`/`style` body, strings stay raw and have no `${ }` (see script) | String value |
| boolean | `true`, `false` | Boolean value (`Token::Boolean`) |
| null | `null` | Absence-of-value / null reference (`Token::Null`) |

#### String interpolation

`${name}` inside a string inserts the value of the variable `name`, as the same
text `print` would show:

```text
let score = 3
print("Score: ${score}")    # Score: 3
```

- Only a variable name is allowed inside `${ }` (spaces around it are fine).
  `${1 + 2}` is a syntax error: `Expected a variable name inside '${ }'`. A `${`
  with no `}` is `Expected '}' to close '${' in string`.
- An unknown name is the usual runtime error, `Undefined variable 'x'.`
- The result is always a string, even for `"${x}"` alone.
- Only `${` starts an interpolation: a lone `$` and plain `{ }` stay text, so CSS
  such as `"p { color: red; }"` is unchanged. `\${x}` writes the text `${x}`.
- Strings written inside a `script`/`style` body are raw JavaScript/CSS, so `${ }`
  there is left as is (JavaScript template literals use it). Bind the text outside
  first to interpolate: `let js = "go(${n})"` then `script() { js }`.
- The parser stores the string as its parts (`--parse` shows
  `(interpolate Score:  score)`); it does not call `to_string`, so shadowing
  `to_string` does not affect it, and `x = x + "${y}"` keeps the fast in-place
  append.


### Identifiers

Identifiers begin with an ASCII letter or `_`, followed by ASCII letters, digits,
or `_`. Names are case-sensitive. Reserved keywords, including attribute names
such as `color`, cannot be binding names. There is no explicit identifier length
limit.

### Comments

- Line comments: `#` through the end of the line.
- Block comments: `#*` through the first `*#`; nesting is not supported.
- Harness annotations use the manifest's `comment_prefix`, `#`.

## Whitespace and termination

- Whitespace significant: only newlines. Spaces and indentation are ignored.
- Statement terminator: newline, at top level and inside element bodies. Inside a body, children may also share one line (`div() { text() { "a" } text() { "b" } }`).
- Block delimiters: braces `{ }` for element bodies. A newline inside braces still ends a line.
- Grouping delimiters: parentheses `( )`. A newline inside parentheses is ignored, so an expression can continue across lines.

## Token output format

For `print("Hello, world!")`, `--tokenize` includes:

```text
Token { token_type: Print, lexeme: "print", line: 1 }
```

Each token reports its enum kind, lexeme, and one-based source line. A string's
lexeme is its contents without the surrounding quotes. `Newline` tokens are hidden
from this output; an `Eof` token is printed last.

## Grammar

```
program     -> ( statement ( NEWLINE | EOF ) )* EOF
statement   -> element
             | ifStmt
             | whileStmt
             | letDecl
             | constDecl
             | funDecl
             | returnStmt
             | renderStmt
             | assignment
             | exprStmt

ifStmt      -> "if" "(" expression ")" block
               ( "else" ( ifStmt | block ) )?
whileStmt   -> "while" "(" expression ")" block
block       -> "{" ( blockStmt | NEWLINE )* "}"
blockStmt   -> element | ifStmt | whileStmt | letDecl | constDecl | funDecl
             | returnStmt | assignment | exprStmt
                                         # element: not in a function, script,
                                         # style, or stylesheet body, or an
                                         # if/while inside one

letDecl     -> "let" IDENTIFIER ( "=" expression )?
constDecl   -> "const" IDENTIFIER "=" expression
funDecl     -> "function" IDENTIFIER function
function    -> "(" params? ")" block
params      -> IDENTIFIER ( "," IDENTIFIER )*
returnStmt  -> "return" expression?
renderStmt  -> "render" "(" expression ( "," renderOption )* ")"
renderOption -> ("title" | "lang") "=" expression
assignment  -> IDENTIFIER "=" expression
exprStmt    -> expression

element     -> ELEMENT "(" attributes? ")" ( "{" body "}" )?
             | ( "script" | "style" | "stylesheet" ) "(" attributes ")"
                                         # only when attributes include src
                                         # body: required except the void
                                         # controls input, checkbox, radio,
                                         # and slider (forbidden) and icon
                                         # (optional)
ELEMENT     -> "button" | "box" | "text" | "image" | "div" | "par" | "input"
             | "checkbox" | "radio" | "slider" | "dropdown" | "option" | "icon"
             | "list" | "item" | "grid" | "row" | "column" | "script" | "style"
             | "stylesheet"
attributes  -> attribute ( "," attribute )*
attribute   -> ( ATTRIBUTE | IDENTIFIER ) "=" expression
ATTRIBUTE   -> "id" | "class" | "align" | "padding" | "margin"
             | "height" | "width" | "color" | "border" | "on_click" | "src"
                                         # IDENTIFIER options are accepted only
                                         # on a component that declares them
body        -> ( child | NEWLINE )*
child       -> element | ifStmt | whileStmt | letDecl | constDecl | funDecl
             | assignment | exprStmt

expression  -> logic_or
logic_or    -> logic_and ( "or" logic_and )*
logic_and   -> logic_not ( "and" logic_not )*
logic_not   -> "not" logic_not | comparison
comparison  -> term ( ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) term )*
term        -> factor ( ( "+" | "-" ) factor )*
factor      -> unary ( ( "*" | "/" ) unary )*
unary       -> "-" unary | exponent
exponent    -> call ( "^" unary )?
call        -> primary ( "(" arguments? ")" )*
arguments   -> expression ( "," expression )*
primary     -> NUMBER | FLOAT | STRING | "true" | "false" | "null"
             | IDENTIFIER | element | "function" function
             | "(" expression ")"
```

Precedence, lowest to highest: `or`, `and`, `not`, comparisons, `+ -`, `* /`, unary `-`, `^`. All binary operators are left-associative except `^`, which is right-associative (`2^3^2` is `2^(3^2)`). Unary `-` binds looser than `^`, so `-2^2` is `-(2^2)`.

Newline rules:
- A top-level statement ends at a NEWLINE (or end of file). Blank lines produce no NEWLINE token.
- Inside `( )` newlines are ignored, so an expression or attribute list can span lines.
- A line ending in a binary operator (or `=` of an assignment) continues on the next line.
- Inside an element body or an `if`/`while` block `{ }`, newlines separate statements, but statements may also share a line.
- `else` must follow the closing `}` on the same line (`} else {`).

Statement notes:
- `assignment` is chosen when a line starts with `IDENTIFIER "="`. `=` is not an expression operator, so assignment cannot appear inside an expression or be chained.
- `print` is a native function, so `print(x)` is an ordinary call expression. `print x` is a parse error (a name followed by a stray value); `print()` is a runtime arity error.
- `function NAME (` starts a declaration; `function (` starts a function expression. A function body holds statements only, like an `if` or `while` block.
- `return` is a parse error outside a function body (`Can't return from top-level code.`) and inside an element body, even one written inside a function (`Can't return from inside an element body.`).
- A call is a postfix operator, so `f(1)`, `make()()` and `(g)(1)` all parse. A newline between the callee and `(` ends the statement instead.

## Parse output format

For `(2 + 3)`, `--parse` prints:

```text
(group (+ 2.0 3.0))
```

Operators use prefix notation, parentheses become `(group <expr>)`, and numbers
include a fractional part (`2.0`). Statements include `(let name <expr>)` and
`(= name <expr>)`; uninitialized declarations print `(let name)`, and
`const name = <expr>` prints `(const name <expr>)`. A call prints
`(call <callee> <args>...)`, so `print(x)` is `(call print x)`. A declaration
prints `(fun name (a b) (body ...))`, a function expression `(fun (a b) (body ...))`,
and `return` prints `(return <expr>)` or `(return)`.
`render` prints `(render <element> (title <expr>) (lang <expr>))`, including only
the options present in the source.

## Semantics

### Values and types

Runtime values are held in a Rust `enum` (a tagged union), `Value` in
`src/ast.rs`:

```rust
enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Nil,
    Component(Rc<Markup>), // shared: head CSS, body HTML, end-of-body JS
    Script(String),    // raw JavaScript body
    Function(Rc<Function>), // user function: definition + closure scope
    Native(Native),    // built-in function such as print
}
```

We chose a tagged union over a `Box<dyn Any>` + downcast approach because it is
the idiom Rust encourages: matching on the enum gives us runtime interrogation
for free, and the compiler forces us to handle every variant. `Box<dyn Any>`
would rebuild Java's answer inside a language that handed us a better one.

Numbers are all `f64` (one numeric type, dynamically typed), so arithmetic uses
floating-point precision even when a source literal looks like an integer.
Operands are evaluated left to right, except when `and` or `or` short-circuits.

`Component` and `Script` are the two component value kinds. A `Component` holds
already-generated `Markup` in three parts: CSS for `<head>`, HTML for the body
in source order, and JavaScript for the end of `<body>`. A `Script` holds a
script element's raw JavaScript body; used as a child it adds
`<script>...</script>` to the end part. Both are markup values: inserted into an
element body, each part is appended raw to the matching part of the page, unlike
strings, which are HTML-escaped.

A component is shared, not copied. `Rc` (a reference-counted pointer) means
reading `card` or reusing it copies a pointer, and a component placed inside
another is stored as a pointer to it rather than a copy of its HTML. The HTML
text is assembled once, when the document is written or the value is printed.
This keeps memory proportional to the page: nesting components forty levels
deep, each adding 1 MB, takes about 130 MB instead of about 1 GB.
Two components are equal (`==`) when they produce the same CSS, HTML, and
JavaScript, whether their parts are shared or written inline.

### Value printing

- Numbers: trimmed, so `5.0` prints as `5` (Rust's `f64` Display does this).
- Null: `null` (represented internally by `Value::Nil`).
- Booleans: `true` or `false`.
- Strings: without quotes, so `"hi"` prints `hi`.
- Components: the stored CSS, HTML, and JavaScript parts joined in that order,
  without an added document wrapper.
- Script components: `<script>` followed by the raw JavaScript and `</script>`.
- Functions: `<fn name>`, or `<fn>` for a function expression; natives print as `<native fn print>`.

### Components as values

Element literals are expressions. Any component can be bound to a variable and
reused:

```
let card = div() {
  text() { "Hello" }
  button() { "Open" }
}

div() {
  card
  card
}
```

- `let card = div() { ... }` evaluates the element immediately and stores its
  HTML fragment as a component value.
- Using `card` as a child of another element inserts that HTML raw, so the tags
  are preserved. Reusing it inserts the same fragment each time.
- The component body runs once, when the binding is evaluated. Its declarations
  belong to the element body's own scope, and any `print` runs at that time.
- Component values are snapshots. Changing a variable used inside the component
  after the binding does not update the stored HTML.
- `let` and assignment share the same rule, so a component can be replaced
  later with `card = text() { "New" }`.
- Element expressions can be used inside `if`/`while` statement bodies even
  though direct element statements there are still rejected. This allows
  conditional component construction:

  ```
  let label
  if (score > 50) {
    label = text() { "Pass" }
  } else {
    label = text() { "Fail" }
  }
  div() { label }
  ```

- A script component keeps its raw JavaScript. Used as a child it emits a
  `<script>` element:

  ```
  let helper = script() { "console.log('hi')" }
  div() { helper }
  ```

  The raw body is also what event handlers will use once `on_click` is
  implemented.

A bare component expression at top level follows the normal expression rule: in
plain file execution its value is computed and discarded, while `--eval` and the
REPL print it. To put a component on a page, use it inside an element body or
pass it to `render`.

### print

- Syntax: `print(expression)`, a call to the native function `print` (see Native functions). It takes exactly one argument and returns `null`. `print x` is a parse error (exit 65); `print()` is a runtime error (exit 70): `Expected 1 arguments but got 0.`
- Output: the value is written to the terminal (stdout) using the rules above. It never becomes part of the generated HTML; page content comes from elements such as `text()`.
- Allowed anywhere an expression is. A call that returns `null` adds nothing to an element body and is not echoed by the REPL or `--eval`, so `print(5)` shows `5` once, not `5` and then `null`. Other `null` values (a literal `null`, a variable holding `null`) still show as `null`.
- Ordering: inside an element, `print` runs immediately while the element is being built, but the element's HTML is printed only when the top-level element finishes. So the `print` line appears before that element's HTML:

  ```
  let x = 7
  div() {
    text() { "page" }
    print(x)
  }
  ```
  prints `7`, then the `<div>` HTML.
- `--parse` shows it as `(call print <expr>)`.

### render

- Syntax: `render(component, option = expression, ...)` on its own line, for example
  `render(box() { text() { "Hello" } }, title = "Greeting", lang = "en")`.
- The first argument is an expression that must evaluate to a component value. It can
  be an element literal or a variable holding a component:
  - `render(div() { text() { "Hello" } })`
  - `let card = div() { text() { "Hello" } }` then `render(card, title = "Card")`
  - A script component renders as `<script>...</script>` at the end of the body.
  - `render()` is a parse error. Expressions that can never be a component are
    also parse errors (exit 65), for example `render(5)`, `render(1 + 2)`, or
    `render(-x)`: `render() expects an element or a component value.` A variable
    is only checked at runtime, so `let x = 5` then `render(x)` is a runtime
    error (exit 70) with the same message.
- Optional named parameters customize the document boilerplate:
  - `title`: evaluated in the enclosing scope, converted with the normal value-printing
    rules, HTML-escaped, and written as `<title>...</title>` inside `<head>`.
  - `lang`: evaluated in the enclosing scope, converted with the normal value-printing
    rules, HTML-escaped, and used for `<html lang="...">`. The default remains `"html"`.
  - Parameters may appear in any order after the component. Unknown, duplicate, or
    malformed parameters are parse errors (exit 65). With no parameters and no
    `style` elements, the document wrapper is unchanged: `<head></head>` and
    `<html lang="html">`.
- Document layout: `<head>` holds the title, then every collected `<style>` in
  source order. `<body>` holds the HTML, then every collected `<script>` in source
  order.
  - Parameter expressions run before the component expression, so they cannot read
    bindings declared inside an inline element body. A component variable was
    already evaluated when its binding ran, so its snapshot is unaffected. A side
    effect in the inline body, such as a `print`, happens after the parameters run.
  - `title` and `lang` must be plain text. A component value is a runtime error
    (exit 70): `title expects text, not a component.` (`lang` reports the same way.)
- `render` is allowed only at top level. It is a parse error inside an element or control-flow body.
- A source file may contain at most one render; a second one is a parse error (exit 65).
- Output path: the source file with its extension replaced by `.html`. `examples/demo.fmyr` writes `examples/demo.html`; an existing file is overwritten.
- After a successful write, interpretation stops. Statements after render do not run.
- Top-level elements before render still print their own documents to stdout.
- `render` prints `Rendered <path>` to stderr on success. It produces no stdout output.
- In the REPL there is no source file, so render reports `render() requires running a .fmyr file.` and the session continues.
- `--parse` shows it as `(render <component> (title <expr>) (lang <expr>))`, including
  only the options present in the source; `--tokenize` and `--parse` never write files.

### script

- Syntax: `script() { ... }`, usable anywhere an element is allowed: at top level,
  nested inside another element, or as the render root.
- The element emits `<script>` followed by its body's expression values and then
  `</script>`. Expression values use the normal value-printing rules and are inserted
  **raw**, without HTML escaping. Consecutive expression values are separated by a
  newline so separate DSL strings do not merge into one JavaScript statement.
- Placement: every script, wherever it is written, is moved to the end of
  `<body>`, after all HTML content, in source order. Scripts usually look up page
  elements, and those exist only after the browser has read them.
- A literal `</script` (any letter case) in the generated JavaScript is written as
  `<\/script`, because the HTML parser ends a script at the first `</script` even
  inside a JavaScript string. JavaScript reads `<\/` the same as `</`, so you write
  `</script>` normally and the document keeps its closing tag. Other `</`, such as
  `x</re/`, are left alone. This applies to inline bodies and `src` files alike.
- `<!--` is written as `<\!--` for the same reason: followed by `<script`, it
  switches the HTML parser to a mode where the real `</script>` no longer closes
  the block. In a JavaScript string `\!` reads as `!`.
- A top-level script prints a complete default document to stdout, like any other
  element. To attach JavaScript to a rendered page, nest the script inside the
  element passed to `render`.
- A script is also a component value: `let helper = script() { "..." }` stores its
  raw JavaScript body. Using `helper` as a child emits `<script>...</script>`;
  `render(helper)` renders it as the document body. The raw body is retained so
  event handlers can use it later.
- Script bodies may contain `let`, assignment, `print`, `if`, and `while`, but
  nested elements are a parse error (exit 65). Using a component value as a
  direct script expression is a runtime error because it would insert HTML into
  JavaScript. `print()` still writes to the terminal, never into the generated
  JavaScript.
- As in other element bodies, only direct expression children contribute output;
  bare expressions inside `if`/`while` bodies are evaluated and discarded. To build
  conditional or repeated JavaScript, accumulate it in a string variable and expose
  that variable as the final expression.
- `src` links a JavaScript file instead of writing it in the body; see
  [src](#src). `src` is the only attribute allowed here.
- Strings written inside the body are raw JavaScript (#59): backslashes reach the
  browser unchanged, so `"console.log('a\nb')"` and `"let re = /\d+/"` work as
  typed, and no escape is rejected. Only `\"` becomes `"`, because a Framyr string
  can't hold a `"` any other way (single quotes work too). Literal newlines are
  allowed. The raw rule is for strings written in the body only: a string bound
  outside (`let js = "a\nb"`) was decoded where it was written. A literal
  `</script>` in the JavaScript closes the HTML tag early; it is not escaped.

### style and stylesheet

- Syntax: `style() { ... }` or `stylesheet() { ... }`. The two names are
  aliases for the same CSS component and are usable anywhere an element is
  allowed. The body is raw CSS, with the same rules as a `script` body: strings
  written in it stay raw (CSS escapes such as `\201C` are kept), expression
  values are inserted without escaping and separated by newlines, nested
  elements are a parse error (`Elements are not allowed inside a style body` or
  `...stylesheet body`), and a component value used as a direct expression is a
  runtime error.
- Placement: every style is collected into `<head>`, wherever it is written, so
  the browser applies it before drawing the page.
- A body containing `</style` (any letter case) is a runtime error (exit 70):
  `Style body contains '</style>', which would end the style early.` Unlike a
  script's `</script`, CSS has no escape that works everywhere, so it is
  rejected. A linked file follows the same rule (see src).
- A style is a component value like any element: `let theme = stylesheet() { "..." }`
  then using `theme` inside an element adds its CSS to `<head>`. Reusing the
  same component twice adds its CSS twice.
- `on_click` is rejected on `style` and `stylesheet` (no visible tag to attach
  to).
- `style` and `stylesheet` are keywords, so they cannot be binding names.

### src

- Syntax: `script(src = expression)`, `style(src = expression)`, or
  `stylesheet(src = expression)`. With `src` the `{ }` may be left out, since
  the element only links a file; an empty `{ }` is also accepted. Without
  `src`, the body is the content and `{ }` is required
  (`Expected '{' to start style body`, exit 65).
- Content rule: `src` and no body reads the file; no `src` uses the body; `src`
  together with a non-empty body is a parse error (exit 65), to avoid deciding
  which one wins: `script with src must have an empty body.`
- The expression must evaluate to a string path; anything else is a runtime error
  (exit 70): `src must be a string.`
- The path is relative to the running `.fmyr` file's folder, which is also where
  `render` writes the `.html`. In the REPL, with no source file, it is relative
  to the current folder. Absolute paths are used as given.
- The file is read and **inlined** when the element runs: its text becomes the
  element's content, placed like any other script or style. The generated page
  stays one self-contained file and does not need the linked file afterwards.
- A file that cannot be read is a runtime error (exit 70):
  `Cannot read file 'assets/missing.css'.`
- A linked script containing `</script` is escaped like an inline one (see
  script). A linked style containing `</style` (any letter case) is a runtime
  error (exit 70), because the inlined CSS would end the block early and CSS has
  no matching escape: `File 'x.css' contains '</style>', which cannot be inlined.`
- `src` is allowed only on `script`, `style`, and `stylesheet`; elsewhere it is
  a parse error: `src is only allowed on script, style, or stylesheet, not div.`
  A second `src` on the same element is a parse error:
  `Duplicate attribute 'src'.`
- A script component with `src` stores the file's JavaScript, so it can also be
  an `on_click` handler: `let h = script(src = "handler.js")`.
- Example: `tests/lab5/render/linked_assets.fmyr` writes

  ```html
  <!DOCTYPE html><html lang="en"><head><title>Assets</title><style>h1 { color: blue; }</style></head><body><div><h1>Linked</h1></div><script>console.log('linked')</script></body></html>
  ```

### on_click

- Syntax: `button(on_click = expression) { ... }`. It is allowed on every
  ordinary tag component, including `box` and the native components. `image`
  rejects it because it has no tag of its own; `script`, `style`, and
  `stylesheet` reject it because they have no visible element for the handler to
  attach to.
- The expression is evaluated in the enclosing scope before the element body
  runs, like `color`. It must produce either:
  - a string, used directly as JavaScript source, or
  - a script component, whose raw JavaScript body is used as the handler.
- A script component used as `on_click` is not also emitted as `<script>`.
  To include the script tag, use the component as an element child as well.
- The handler is emitted as a double-quoted `onclick` attribute. HTML-special
  characters are escaped in the generated source; the browser decodes the
  attribute before compiling it. Single quotes are left alone inside the
  double-quoted attribute, so handlers remain readable.
- A duplicate `on_click` on one element is a parse error.
- Direct handler:

  ```
  button(on_click = "alert('Hello!')") { "Say hello" }
  ```

- Script component handler:

  ```
  let hello = script() { "alert('Hello!')" }
  button(on_click = hello) { "Say hello" }
  ```

- Shared function defined in a script, called by the handler:

  ```
  let helpers = script() { "function greet() { alert('Hello!') }" }

  render(div() {
    button(on_click = "greet()") { "Say hello" }
    helpers
  })
  ```

  Here `helpers` is emitted as a `<script>` and the button calls `greet()`.
  Passing `helpers` directly as `on_click` would use the function declaration
  itself as the click handler, which does nothing useful.
- Handlers run later in the browser's global scope; `this` is the element and
  `event` is available. Framyr variables are evaluated at build time, so their
  values are baked into the generated JavaScript. Use JavaScript variables for
  state that changes while the page is open.
- Inline handlers may be blocked by a strict Content Security Policy (see Known
  limitations).

### on_change

- Syntax: `input(on_change = expression)`. It is allowed on `input`, `checkbox`,
  `radio`, `slider`, and `dropdown`; other elements report
  `on_change is not supported on <element>.` (exit 65).
- Like `on_click`, the expression must be a JavaScript string or a script
  component. The handler is emitted as a double-quoted `onchange` attribute and
  script components are not also emitted as `<script>`.
- A duplicate `on_change` on one element is a parse error.

  ```
  input(name = "user", on_change = "saveUser(event.target.value)")
  dropdown(on_change = "applyFilter()") {
    option(value = "all") { "All" }
  }
  ```

### Truthiness

Only `false` and `null` are falsey. Numbers (including `0`) and strings
(including `""`) are truthy. `not` returns the inverse truthiness as a boolean.
`and` and `or` also return booleans: `and` skips its right operand when the
left operand is falsey, and `or` skips it when the left operand is truthy.

### Operator semantics

- `-`, `*`, `/`, and `^` require two numeric operands. Comparisons (`<`, `<=`,
  `>`, `>=`) also require two numbers. A wrong operand type raises a runtime
  error with exit code 70.
- `+` accepts either two numbers or two strings. Two strings concatenate;
  mixing a string and a number raises a runtime error with exit code 70.
- `x = x + expr` where `x` holds a string appends to `x` in place instead of
  building a new string, so building text in a loop is linear rather than
  quadratic (200,000 appends: well under a second, instead of minutes). The
  result and errors are the same as ordinary assignment: `x` is read first, the
  right side runs once, and a non-string right side is the same `+` error.
- Division follows IEEE 754 behavior: dividing a positive or negative number by
  zero produces `inf` or `-inf`, and `0 / 0` produces `NaN`.
- Equality (`==`, `!=`) accepts values of any types; values of different types
  are unequal.
- Comparisons are strict at `<` and `>` and inclusive at `<=` and `>=`; for
  example, `2 < 2` is `false` and `2 <= 2` is `true`.

### Errors during evaluation

Invalid syntax, an unclosed grouping, or an unterminated string exits with code
65 and produces no evaluated output. The parser collects errors and synchronizes
at a newline or enclosing closing brace so later independent errors can also be
reported. A runtime error exits with code 70 and stops subsequent statements.
Earlier output and assignments remain in effect. A failing top-level element does
not emit its partially built HTML, though any `print` already executed inside it
remains visible. In the REPL an error returns to the prompt; it does not end the
session or erase earlier global bindings.

### Scope and bindings

- Declaration: `let name = expression`, or `let name` with no value yet. `let` creates the binding in the current scope. The initializer runs before inserting the new binding; a failed initializer inserts nothing. An inner `let x = x` reads the enclosing `x` before shadowing it.
- Constants (#32): `const name = expression` declares like `let`, but the value is required (`const x` alone is a syntax error: `Expected '=' after constant name`) and the binding can never be assigned again. Assigning to it, from any scope or function that finds it, is a runtime error (exit 70): `Cannot assign to constant 'x'.` An inner `let x` may still shadow a constant `x`; the new binding is an ordinary one.
- Scopes: the file (or REPL session) is the global scope. Every element body `{ ... }` is a new scope nested inside the one around it, to any depth. Bindings declared in a body disappear when the body ends.
- Lookup is lexical (static scope): each scope links to the scope around it in the source, not to the active caller. A function call's scope links to the scope where the function was created (its closure), so a function body sees the bindings around its definition, never its caller's locals. Search starts in the innermost scope and the first matching binding wins. `tests/lab5/functions/lexical_vs_dynamic.fmyr` shows the difference.
- Closures capture variables, not copies: a function sees later assignments to the bindings it captured, and an assignment inside a function updates the captured binding.
- Errors in a body: each body restores its enclosing environment while the error propagates, so the REPL returns to its global scope. Earlier assignments to surviving outer bindings remain in effect.
- Visibility: a binding becomes visible after its `let` executes, for the remaining statements of that scope and nested bodies. There is no hoisting. Element attributes run before entering the element body and therefore cannot use declarations from that body.
- Component bindings: `let card = div() { ... }` evaluates the element immediately. Its body is its own scope; local declarations disappear when the body ends, while the generated HTML is stored in the binding. Reusing the binding does not re-run the body, so it captures the values that existed when it was bound.
- Types: dynamic. A variable has no fixed type; assignment may give it a value of any type (`let x = 5` then `x = "hi"` is allowed).
- Assignment: `name = expression` on its own line, a statement, not an expression. It evaluates the value, then updates the nearest scope (innermost outward) that already has `name`; an assignment inside an element body can update an outer binding. It never creates a binding, and it prints nothing.
- Assignment errors: an unknown name is a runtime error (exit 70): `Undefined variable 'name'.` A target that isn't a plain name (`(1 + 2) = 3`) is a parse error (exit 65): `Invalid assignment target.` Chained assignment (`a = b = 3`) and assignment used as a value (`let y = (x = 5)`) are parse errors (exit 65).
- Redeclaration in the same scope: an error. `let x = 1` then `let x = 2` is a runtime error (exit 70): `Variable 'x' already declared.`
- Uninitialized variable holds: nothing. `let x` has no value until its first assignment; reading it first is a runtime error (exit 70): `Variable 'x' used before assignment.`
- Shadowing: allowed across scopes. An inner `let x` hides an outer `x` inside that body without changing it; after the body ends, the outer `x` is visible again with its old value.
- Undefined name: runtime error with exit 70: `[line N] Runtime error: Undefined variable 'name'.` Name resolution runs when a read or assignment executes, using the current environment; there is no separate static name-resolution pass. This matches the interpreter's execution model, including branches that are never evaluated.

### Binding time and storage lifetime

Scope describes where a binding is visible; lifetime describes how long its
storage exists. These are separate from the time a name acquires a value or type.

| Event | Binding and storage behavior |
|---|---|
| File/REPL starts | A global environment is created once for that run or session. |
| `let` executes successfully | A named storage slot is inserted into the current environment after evaluating the initializer. With an initializer, its value and runtime type are established now. A component initializer is rendered now; the binding stores the finished HTML fragment. |
| `let name` executes | Storage exists, but no value or type is assigned yet. This differs from explicitly storing `null`. |
| Assignment executes | The nearest existing slot gets the new value and its runtime type; storage is reused and the type may change. |
| Element or control-flow body starts | A new scope is created, linked to the current one, and becomes current; declarations create slots as they execute. Each loop iteration has a fresh scope. |
| Function call starts | A new scope is created, linked to the function's closure scope, and holds the parameters. Each call has a fresh scope. |
| Body or call ends, normally or with an error | The previous scope becomes current again. The body's storage is released unless a function created inside it still refers to it; then it lives as long as that function does. Outer bindings survive. |
| File/REPL ends | The global environment and its bindings are released. |

Global bindings have run/session duration once declared. Body-local storage
usually lasts for that body activation, but a closure can keep it longer: in
`makeCounter`, `count` outlives the call that declared it because the returned
function still refers to its scope (`tests/lab5/functions/counter_outlives_call.fmyr`).
The Rust implementation is a parent chain: each `Scope` is an
`Rc<RefCell<Scope>>` holding its bindings and a pointer to its parent, and it is
freed when nothing (running code, a child scope, or a function) points to it.
A stack could not do this, because a stack frees scopes strictly in reverse
order. A function stored in the scope it captured forms a reference cycle,
which `Rc` alone never frees. So when a block or call ends, the interpreter
checks whether the only references left to its scope come from its own
functions that nothing else holds; if so, it clears the scope and both are
freed. A helper declared in a loop or a called function is therefore freed
with it. Longer cycles, such as a function made in an inner block and
assigned to an outer variable, are still kept until the process exits.

The scope tests provide concrete traces:

| Rule | Evidence |
|---|---|
| Create/read initialized bindings | `tests/lab4/bindings/declare_and_read.fmyr` |
| Bind a component once, reuse its HTML | `tests/lab5/components/bind_button.fmyr`, `tests/lab5/components/reuse.fmyr` |
| Component snapshot ignores later assignments | `tests/lab5/components/snapshot.fmyr` |
| No read before declaration | `tests/lab4/bindings/read_before_declaration.fmyr` |
| Explicit null is initialized | `tests/lab4/bindings/null_is_initialized.fmyr` |
| Uninitialized read versus assignment | `tests/lab4/bindings/uninitialized_read.fmyr`, `tests/lab4/assignment/assign_uninitialized.fmyr` |
| Dynamic type changes; illegal redeclaration | `tests/lab4/assignment/change_type.fmyr`, `tests/lab4/bindings/redeclare.fmyr` |
| Inner shadowing preserves outer value | `tests/lab4/scopes/shadowing.fmyr` |
| Initializer reads before installing inner binding | `tests/lab4/scopes/initializer_reads_outer.fmyr` |
| Lookup and assignment across two bodies | `tests/lab4/scopes/two_levels.fmyr`, `tests/lab4/scopes/assign_two_levels.fmyr` |
| Assignment chooses nearest binding | `tests/lab4/scopes/assign_nearest_shadow.fmyr` |
| Inner binding disappears after body ends | `tests/lab4/scopes/inner_gone_after_body.fmyr` |
| Header reads enclosing scope | `tests/lab4/rendering/scoped_colors.fmyr`, `tests/lab4/rendering/header_before_body.fmyr` |
| Session persistence and cleanup after success/error | Manual REPL inputs and expected results in `tests/lab4/manual/` and `tests/lab4/README.md` |


### Control flow and functions

- `if (condition) { ... } else { ... }`: parentheses and braces are required. The condition uses the truthiness rule above, and only the chosen branch runs; the other branch is never evaluated. `else` is optional: with no `else`, a falsey condition does nothing. `else if (...) { ... }` chains another condition.
- `else` goes on the same line as the closing `}` (`} else {`), because the newline after `}` ends the `if` statement.
- Each branch body is its own scope, like an element body: a `let` inside it disappears when the branch ends, and assignment can update outer bindings.
- Branch and loop bodies may hold elements (#98). Inside an element body, an element in an `if`/`while` adds its HTML to that element, at the position of the `if`/`while` and in source order; a `while` adds its elements once per iteration. At top level, an element in an `if`/`while` prints its page the same way a top-level element does. Inside a function, script, style, or stylesheet body, an element in an `if`/`while` is still a parse error (exit 65), the same rule as the body itself.

  ```text
  div() {
    if (logged_in) {
      text() { "welcome" }
    } else {
      button() { "log in" }
    }
  }
  ```
- Bare expressions in a branch or loop body (such as `"text"`) are evaluated but add nothing to the HTML; wrap text in an element (`text() { "..." }`).
- `while (condition) { ... }`: checks the condition, runs the body if truthy, and checks again. A falsey first check runs the body zero times. Assignment in the body updates the outer binding, which is how a loop ends. Each iteration gets a fresh body scope, so a `let` inside the body is new every time (no redeclaration error) and is gone after the loop. There is no `for` loop yet.
- Logical operators return booleans, using the short-circuit rules above.
- Dangling else binds to: the nearest `if`. With required braces the question only arises through `else if`, which always belongs to the `if` just before it.
- Declaration: `function name(a, b) { ... }` creates a function and binds `name` in the current scope, like `let`. Declaring the same name twice in one scope is a runtime error: `Variable 'name' already declared.` Duplicate parameter names are a parse error.
- Expression: `function(a, b) { ... }` is a value, usable anywhere an expression is, e.g. `let f = function(x) { return x * 2 }`.
- Recursion and mutual recursion need no special case: a body looks names up when it runs, so it finds its own name (or one declared later in the same scope).
- Call: `f(args)`. The callee, then the arguments left to right, are evaluated in the caller's scope. Calling a value that isn't a function is a runtime error: `Can only call functions.` The argument count must equal the parameter count, for user functions and natives alike: `Expected 2 arguments but got 1.`
- Each call gets a fresh scope holding the parameters, linked to the function's closure (see Scope and bindings). Locals never carry over between calls.
- `return expression` ends the call with that value, from any depth of `if`/`while` inside the body. A bare `return`, or a body that ends without one, gives `null`.
- Bare expressions inside a function body are evaluated but not echoed, even under `--eval`.
- Call depth: more than 1000 nested calls is a runtime error: `Stack overflow.` (exit 70). The REPL keeps working afterwards. The interpreter runs on a thread with a 256 MB stack, so this limit is reached before the Rust stack runs out, also in debug builds.
- Nesting depth: source that nests more than 1000 levels is a syntax error (exit 65): `Too deeply nested (the limit is 1000 levels)`. A level is a parenthesis, a unary `-` or `not`, a `^`, a call `f(...)`, an element's attribute list `div(...)` (an attribute value can itself be an element), a `{ }` body, an `else if`, or one more operator in a chain (`1 + 1 + ...` with 1001 operators is too deep, because each `+` makes the tree one level deeper). Levels add up along the tree: a chain, a `^`, or a call counts from the depth of its left side, so 600 parentheses under 600 `+` operators is 1200 levels and is rejected even though each part alone is under the limit. The count can run slightly above the tree's real depth (never below it), for a deeply nested operand at the end of a very long chain. Without this limit, deep nesting overflowed the Rust stack and aborted the process (#53).
- Function values: `==` is true only for the same function value, so two counters from one factory are not equal. Used as page text, a function shows as `<fn name>`.

## Native functions

Natives are functions written in Rust and bound before user code runs, one scope
outside the global scope, so a program may reuse their names at top level
(`let length = 3`). They use the same call path and arity check as user functions.

| Name | Arity | Returns | Notes |
|---|---|---|---|
| `print(x)` | 1 | `null` | Writes `x` to the terminal using the value printing rules |
| `to_string(x)` | 1 | string | The text `print` would show |
| `length(s)` | 1 | number | Characters in a string; a non-string is a runtime error: `length() expects a string.` |
| `type_of(x)` | 1 | string | `number`, `string`, `bool`, `null`, `component`, `script`, or `function` |

## Errors and diagnostics

Examples of current diagnostics:

```text
Error at '=': Expected variable name after 'let'
[line 1] Runtime error: Undefined variable 'missing'.
```

Scanner and runtime diagnostics include a one-based source line. Parser errors
identify the offending token, end of line, or end of input; parser line numbers
are tracked separately in issue #75.

| Failure | Exit code |
|---|---|
| Invalid CLI usage | 64 |
| Lexical or syntax error, before execution | 65 |
| Runtime error, including undefined/uninitialized names and redeclaration | 70 |
| I/O failure | 74 |
| Successful file execution or a REPL session ending at EOF | 0 |

In the REPL, scan/parse/runtime errors print to stderr and return to the next
prompt. Its global bindings survive. Input currently accepts one complete line at
a time; a nested element can be entered on one line. Multiline REPL input is
tracked in issue #74.

## Testing conventions


| Folder | Activity | Mode | Flag |
|---|---|---|---|
| tests/lab0 | Execution smoke test | sidecar | none |
| tests/lab1 | Scanner | sidecar | `--tokenize` |
| tests/lab2 | Parser | sidecar | `--parse` |
| tests/lab3 | Evaluator | inline | `--eval` |
| tests/lab4 | Context | inline | none |
| tests/lab5 | Control flow, render options, script/style/stylesheet elements, linked files, attributes, components, native components, `on_click`, and `on_change` | inline | none |


Parser recovery cases run through the same annotated file harness in
`tests/lab4/recovery/`. They deliberately contain multiple syntax errors to check
synchronization and verify that earlier valid statements do not execute. The
harness applies its normal 15-second timeout.

REPL persistence and recovery are demonstrated manually using the `.repl` inputs
in `tests/lab4/manual/`. Run `./run` and enter their lines, or feed a demonstration
into the REPL:

```bash
./run < tests/lab4/manual/nested_error.repl
```

[Lab 4 demonstrations](tests/lab4/README.md) lists the expected values, diagnostics,
and example output. The `.repl` inputs are not automatically asserted by CI.

Run locally with:

```bash
curl -sSL https://raw.githubusercontent.com/WhiteLicorice/cmsc-124-harness/v1.1/run_tests.py -o run_tests.py
./build.sh
for lab in tests/lab{0..5}; do
  python3 run_tests.py "$lab" || exit 1
done
```

## Sample code

Run [examples/scoped-button.fmyr](examples/scoped-button.fmyr) with:

```bash
./run examples/scoped-button.fmyr
```

```text
let shade = "blue"
div(color = shade) {
  "Choose an action: "
  let shade = "red"
  button(color = shade) { "Submit" }
}
print(shade)
```

Output:

```html
<!DOCTYPE html><html lang="html"><head></head><body><div style="color:blue;">Choose an action: <button style="color:red;">Submit</button></div></body></html>
blue
```

The div's text is blue and the button's label is red. `color` sets the CSS text
color, rather than the background. The div header reads the global `shade` before
entering its body. The inner declaration supplies red to the button header; after
the body ends, `print(shade)` still reads blue. The button is a static HTML control
unless it has an `on_click` handler; JavaScript behavior can also be added with a
nested `script` element.

`div`, `text`, `par`, and `button` generate HTML tags (`div`, `h1`, `p`, and
`button`); `box` is a `div` with a default border, and the native components map
to their HTML controls. Their attributes are evaluated in the enclosing scope
before the body runs and escaped for the generated HTML. `color` must be a
string, and the CSS interprets it. Text content is also escaped. `on_click` and
`on_change` expressions are also evaluated before the body and emit inline
handlers. See [Attributes](#attributes) for the full list and value rules;
`image` still emits only its contents and rejects attributes.

Run [examples/interactive.fmyr](examples/interactive.fmyr) to see document
options, component values, and `on_click` together:

```text
let heading = "Interactive Demo"

let hello = script() {
  "alert('Hello!')"
}

render(div() {
  text() { heading }
  button(on_click = hello) { "Say hello" }
}, title = heading, lang = "en")
```

This writes `examples/interactive.html` with `<html lang="en">`, a `<title>`,
and a button carrying `onclick="alert('Hello!')"`.

Run [examples/components.fmyr](examples/components.fmyr) to see components bound
to variables and reused:

```text
let heading = text() { "Components as values" }

let card = div() {
  heading
  par() { "The card is bound once and passed to render." }
}

render(card, title = "Component values")
```

This writes `examples/components.html`:

```html
<!DOCTYPE html><html lang="html"><head><title>Component values</title></head><body><div><h1>Components as values</h1><p>The card is bound once and passed to render.</p></div></body></html>
```

Run [examples/functions.fmyr](examples/functions.fmyr) to see a page built by
functions: each card comes from one call, a closure numbers the cards, and a
recursive function builds a countdown:

```bash
./run examples/functions.fmyr
```

It prints `cards made: 3`, then writes `examples/functions.html`.

Run [examples/native-components.fmyr](examples/native-components.fmyr) to see the
form controls and layout components together in one rendered page.

## Design rationale

Element bodies provide the DSL's nested binding forms. `let` creates a local
binding, while assignment searches for an existing one. Assignment is a statement,
so it cannot silently become a value inside a larger expression. Optional
initializers use a separate uninitialized state to catch reads before assignment.
The same environment and executor serve files, element bodies, control flow, and
the REPL; the entry point only selects whether bare values are displayed.

Element literals are expressions that render eagerly to component values. This
keeps `Value` owned (no borrowed ASTs or source lifetimes), makes reuse a simple
HTML fragment insertion, and matches the imperative rule that a `let` initializer
is evaluated when the `let` runs. Lazy templates, component props, and closures
would each need a larger evaluation model, so they remain future work.

## Known limitations

- REPL submissions must be complete on one line (#74).
- Parser diagnostics currently lack line numbers (#75).
- `id`, `class`, `color`, `align`, `padding`, `margin`, `height`, `width`, and
  `border` affect every ordinary tag component, including `box`. `image` still
  emits only its contents and rejects attributes; image rendering remains
  planned. The remaining events after `on_click` and `on_change` remain planned.
- `on_click` and `on_change` only accept a JavaScript string or a script
  component. There are no Framyr function handlers. `image`, `script`, `style`,
  and `stylesheet` reject event attributes. Inline handlers may be blocked by a
  strict Content Security Policy.
- `dropdown` and `list` do not structurally enforce their child components;
  `option` inside `dropdown` and `item` inside `list` produce the intended HTML,
  but other children are written as-is.
- Layout components use their default inline styles only. `row`, `column`, and
  `grid` expose `gap` and grid sizing, but not flex alignment options yet; use
  `class` plus a stylesheet for the rest.
- Component values are eager HTML snapshots, not lazy templates. Reusing one does
  not re-run its body or update it after outer bindings change. There are no
  component props or closures yet.
- A bare component expression at top level is still a bare expression: plain file
  execution computes and discards it. Use the component inside an element body or
  pass it to `render`.
- `render` is top-level only, limited to one call per file, and unavailable in
  the REPL. Its first argument must evaluate to a component value. It overwrites
  an existing sibling `.html` file. Its document options are limited to `title`
  and `lang`.
- Direct element statements are still rejected inside `if`/`while` and script
  bodies; element expressions may be used there as values. Component values used
  as script expressions are a runtime error.
- `script`, `style`, and `stylesheet` content written in the body is emitted raw;
  a literal closing tag in it is not escaped. Linked files are checked for their
  closing tag instead. Only `src` is allowed on these elements; other attributes
  and event attributes are rejected.
- `src` inlines files; it never emits `<script src>` or `<link>` tags, so
  remote URLs are not supported.
- Extremely deep expressions can overflow the host stack (#53).

## Changelog


| Activity | What changed in the language |
|---|---|
| Lab 1 | Token stream, keywords, literals, operators, and comments. |
| 1PR1 | defined valid tokens and operators (ie. Grammars) |
| 1PR2 | expanded on keywords and allowed tokenizer to detect them |
| Lab 4 | Mutable bindings, lexical body scopes, explicit printing, file execution, and scoped button colors. |
| Lab 5 | `render(element, title = ..., lang = ...)` customizes the document wrapper and ends interpretation; `script() {}` embeds raw JavaScript; `style() {}` and `stylesheet() {}` embed CSS into `<head>`; `src` inlines linked `.js`/`.css` files; all scripts move to the end of `<body>`. |
| Components | Element literals are expressions; `let`/assignment can bind any component; component values are inserted raw as children; `render` accepts an element or component variable; script components retain raw JavaScript. |
| Events | `on_click = <string or script component>` emits an inline `onclick` handler on ordinary tag components; `on_change` does the same for form controls. |
| Native components | Added `input`, `checkbox`, `radio`, `slider`, `dropdown`, `option`, `icon`, `list`, `item`, `grid`, `row`, and `column`. `box` is now a `div` with a default border. Component options are contextual names rather than reserved keywords. |
| Styling | `id` and `class` emit HTML attributes; `align`, `padding`, `margin`, `height`, `width`, `border`, and `color` emit CSS; numbers become pixels for lengths. Added `stylesheet()` as an alias for `style()`. |
| Functions | `function` declarations and expressions, calls with arity checks, `return`, lexical scope with closures that capture variables, a 1000-call depth limit, and natives `print`, `to_string`, `length`, `type_of` (`print` is now a native call, not a statement). |
