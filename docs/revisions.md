## Revisions
1. Stack -> a parent chain, so a closure's variables stay alive after its function returns.
    ```
    function makeCounter() {
      let count = 0
      return function() {
        count = count + 1
        return count
      }
    }
    let c = makeCounter()
    print(c())   # 1  (count survived makeCounter returning)
    print(c())   # 2
    ```
2. A call's scope sits on the function's definition scope, not the caller's (lexical scope).
    ```
    let greeting = "Hello"
    function greet() { print(greeting) }
    function rude() {
      let greeting = "Go away"
      greet()
    }
    rude()   # Hello, not Go away
    ```
3. Closures capture variables, not copies.
    ```
    let x = 1
    function show() { print(x) }
    x = 2
    show()   # 2
    ```
4. Added `function name(a, b) { }` declarations and `function(a, b) { }` expressions.
5. Added calls `f(x)`, with checks for non-functions, argument count, and depth (max 1000).
6. Added `return`; no `return` gives `null`. It is an error at top level and inside element bodies.
7. `print` is now a native. Added natives `to_string`, `length`, `type_of`.
8. A call that returns `null` is not echoed and adds nothing to the HTML.
    ```
    > print(5)
    5            # before: 5, then null
    ```
9. Source text is kept alive for the whole run, so REPL functions work across lines.
10. Interpreter runs on a 256 MB stack, so deep recursion gives `Stack overflow.` instead of a crash.
11. String append fast path is skipped when the right side has a call.
12. Updated six Lab 4 tests for `print` being a native.
13. Added 33 function tests, `examples/functions.fmyr`, and README updates.

### Error kinds
1. Runtime errors are an enum (`RuntimeErrorKind`) instead of free text. Each message is written once; every message is unchanged. Parse errors are not changed. (#107)

### Elements in if/while
1. Elements are allowed inside `if`/`while` bodies. Inside an element body they join that element's HTML, in source order. (#98)
    ```
    div() {
      if (logged_in) { text() { "welcome" } } else { button() { "log in" } }
    }
    ```
2. At top level, an element in an `if`/`while` prints its page like a top-level element.
3. Function, script, and style bodies still reject elements, also inside their `if`/`while`.

4. Bare text in an `if`/`while` body (`if (c) { "hi" }`) still adds nothing; wrap it in an element: `text() { "hi" }`.
5. README grammar: `blockStmt` now lists `element`, with the function/script/style exception.

### Constants
1. `const name = value` makes a binding that can't be reassigned: `Cannot assign to constant 'x'.` (exit 70). The value is required. An inner `let` may still shadow it. (#32)
2. README grammar: `constDecl` is listed in `statement`, `blockStmt`, and element-body `child`.

### Bug fixes
1. The big string-append test now checks the final length; the old check (`js == js + ""`) was always true. (#112)
2. The fast string append now fails loudly (`unreachable!`) instead of silently skipping, if its "x is still a string" assumption ever breaks. (#112)
3. Nesting deeper than 1000 levels is a syntax error (exit 65) instead of a crash (exit 134). Counted: parentheses, unary `-`/`not`, `^`, calls, element attribute lists, `{ }` bodies, `else if`, and each operator in a chain like `1 + 1 + ...`. (#53)
    ```
    ((((...1001 times...1))))   # Error: Too deeply nested (the limit is 1000 levels)
    ```
    Levels add up: a chain, `^`, or call counts from the depth of its left side, so `((...600...)) + 1 + ...600` is 1200 levels and is rejected.
4. String escapes `\"` `\\` `\n` `\t` are decoded; any other escape is a syntax error (exit 65). `--tokenize` still shows the raw text. (#59)
    ```
    print("say \"hi\"")   # say "hi"   (before: the \" ended the string)
    ```

5. Strings written inside `script()`/`style()` stay raw, so JavaScript and CSS are written as usual (`'a\nb'`, `/\d+/`). Only `\"` becomes `"`.
    ```
    script() { "console.log('a\nb')" }   # the browser gets console.log('a\nb')
    ```
6. Because of that, bad escapes are checked by the parser instead of the scanner; the error shows its line once #75 lands.

### Styling attributes and stylesheet
1. `id` and `class` are emitted as escaped HTML attributes, so CSS selectors can target elements. (#99)
    ```fmyr
    div(id = "card", class = "panel") { text() { "Hello" } }
    ```
2. `align`, `padding`, `margin`, `height`, `width`, `border`, and `color` are emitted as CSS. A number becomes pixels for the length attributes; a string is written as CSS as-is. `align` accepts `start`, `center`, or `end`. A number for `border` means `<n>px solid`.
3. Invalid attribute values are runtime errors (exit 70), and every attribute may appear at most once per element (`Duplicate attribute 'id'.`, exit 65).
4. `box` and `image` reject attributes because they emit only their contents; `script`, `style`, and `stylesheet` accept only `src`.
5. `stylesheet() { ... }` is an alias for `style() { ... }`: both collect CSS into `<head>` and support `src`.
6. Text inside `box` and `image` is HTML-escaped like other element text. (#87)

### Truthiness
1. `0`, `-0`, and `""` are falsey, along with `false` and `null`; everything else, including `NaN`, is truthy. (#58)
    ```fmyr
    not 0        # true   (before: false)
    not ""       # true   (before: false)
    0 and true   # false  (before: true)
    "" and true  # false  (before: true)
    ```
2. `not`, `and`, `or`, `if`, and `while` all use the same `is_truthy` rule.
3. `and`/`or` still short-circuit and still return booleans: `0 and ("a" - 1)` is `false` without evaluating the failing right side.

### String interpolation
1. `${name}` inside a string inserts a variable's value. Only a variable name is allowed inside. (#102)
    ```
    let score = 3
    print("Score: ${score}")   # Score: 3
    ```
2. `${`, not `{`, starts it, so CSS like `"p { color: red; }"` is unchanged. `\${` writes a literal `${`.
3. Stored as its own node (`Expr::Interpolated`), not rewritten to `+ to_string(...)`: shadowing `to_string` can't break it, and appending in a loop stays fast.
4. Not inside `script()`/`style()` strings: there `${ }` stays for JavaScript template literals.
5. In a string that spans several lines, an error in `${name}` points at that name's own line, not the line where the string closes.
