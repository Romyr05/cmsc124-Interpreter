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

