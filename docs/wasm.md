# Framyr in the browser: the WebAssembly build

How the Framyr interpreter runs inside a web page, what changed in this repo
to make that possible, and how to move the result into the website repo.

Contents

1. [The problem](#1-the-problem)
2. [What WebAssembly is](#2-what-webassembly-is)
3. [Compile targets](#3-compile-targets)
4. [Library vs binary: lib.rs and main.rs](#4-library-vs-binary-librs-and-mainrs)
5. [Capture mode: output without a terminal or files](#5-capture-mode-output-without-a-terminal-or-files)
6. [The bridge: wasm-bindgen](#6-the-bridge-wasm-bindgen)
7. [The build tool: wasm-pack](#7-the-build-tool-wasm-pack)
8. [Where everything is](#8-where-everything-is)
9. [What was tested](#9-what-was-tested)
10. [Moving it to the website repo](#10-moving-it-to-the-website-repo)
11. [Limits and gotchas](#11-limits-and-gotchas)
12. [Glossary](#12-glossary)
13. [Check your understanding](#13-check-your-understanding)

---

## 1. The problem

The interpreter is a Rust program. `cargo build` turns it into a native
executable (`target/release/rust`): machine code for your CPU (x86-64) that
asks Linux for things like "write to the terminal" and "write this file".

A playground runs in a visitor's browser. That gives two problems:

- **A browser cannot run a native executable.** It runs JavaScript, and
  WebAssembly.
- **A web page has no terminal and no filesystem.** Before this change, the
  interpreter showed its output in three ways, and all three need the OS:

  | Output | Old code | Needs |
  |---|---|---|
  | `print(x)` | `println!` in `src/natives.rs` | a terminal (stdout) |
  | a top-level element, e.g. `div() { "x" }` | `println!` in `src/environment.rs` | a terminal (stdout) |
  | `render(...)` | `fs::write` in `src/render.rs` | a filesystem |

So the work had two parts:

1. Compile the interpreter to WebAssembly instead of x86-64 (sections 2, 3, 4, 6, 7).
2. Give the interpreter a mode where output goes into strings instead of the
   OS (section 5).

The interpreter itself (scanner, parser, evaluator, code generator) did not
change. It never needed the OS, only the edges did.

## 2. What WebAssembly is

**WebAssembly (wasm)** is a compact binary instruction format that every modern
browser can run, alongside JavaScript. Think of it as machine code for an
imaginary CPU that every browser implements.

- **It is a compile target, not a language you write.** You write Rust (or C,
  Go, ...) and the compiler outputs a `.wasm` file instead of an x86-64
  executable. Same source, different output.
- **It is fast.** The browser compiles the `.wasm` to real machine code when it
  loads, so Framyr runs at close to native speed. Rewriting the
  interpreter in JavaScript would have been both slower and a lot of work.
- **It is sandboxed.** A wasm module can touch nothing outside itself: no files,
  no network, no DOM, no terminal. It can only call functions that JavaScript
  explicitly hands it, and JavaScript can only call functions the module
  explicitly exports. That is why section 5 was needed: the interpreter had to
  stop reaching for the OS.
- **Its memory is one big byte array** called *linear memory*. All Rust data
  (strings, `Vec`s, the AST, scopes) lives in that array. JavaScript can see the
  array but not Rust's types. A Rust `String` is just "some bytes at offset
  X, length Y" from JavaScript's point of view. Section 6 explains how text gets
  across.
- **It can only pass numbers** directly across the JS ↔ wasm boundary (integers
  and floats). Strings and objects must be copied through linear memory.

What the wasm does in this project: **`framyr_bg.wasm` is the whole Framyr
interpreter**: scanner, parser, environment, evaluator, code generator,
compiled into 207 KB. When the playground calls `run(code)`, the visitor's
browser scans, parses and evaluates that Framyr program locally. No server is
involved. Vercel only serves the file, the same way it serves an image.

## 3. Compile targets

Rust names platforms with a **target triple**: `architecture-vendor-os`.

| Target | Meaning | Used for |
|---|---|---|
| `x86_64-unknown-linux-gnu` | 64-bit x86 CPU, Linux, GNU C library | the CLI (`cargo build`, your default) |
| `wasm32-unknown-unknown` | 32-bit WebAssembly, **no** vendor, **no** operating system | the playground |

The second `unknown` is the important part: **no OS**. On this target, Rust's
standard library still has `String`, `Vec`, `HashMap`, `Rc`, `RefCell`,
everything the interpreter uses. But anything that would ask an OS does not work:
`std::fs::read_to_string` returns an error, `println!` goes nowhere, and
`std::thread` cannot spawn.

`rustup target add wasm32-unknown-unknown` downloaded the standard library
pre-compiled for that target. You can compile for it directly:

```sh
cargo build --lib --release --target wasm32-unknown-unknown
```

but you will normally let `wasm-pack` do it (section 7).

## 4. Library vs binary: lib.rs and main.rs

A Cargo package can contain:

- a **binary crate**, rooted at `src/main.rs`: has `fn main()`, becomes an
  executable;
- a **library crate**, rooted at `src/lib.rs`: no `main`, just code other crates use;
- or both. Then the binary uses the library exactly like an outside
  dependency.

Before: only `main.rs`, which declared every module (`mod parser;` etc.).

After:

```
                ┌──────────── library crate "framyr" (src/lib.rs) ────────────┐
                │ scanner, parser, environment, evaluator, code_generator,    │
                │ render, natives, ...                                        │
                │ + pub fn run(source) -> RunResult   (the playground entry)  │
                └───────────────▲─────────────────────────────▲───────────────┘
                                │ use framyr::...             │ compiled to wasm
          ┌─────────────────────┴──────────┐      ┌───────────┴────────────────┐
          │ binary "rust" (src/main.rs)    │      │ pkg/framyr_bg.wasm          │
          │ CLI: args, files, 256 MB thread│      │ + pkg/framyr.js (JS glue)   │
          │ → target/release/rust          │      │ → the playground            │
          └────────────────────────────────┘      └────────────────────────────┘
```

Why split it this way:

- `main.rs` is the part that **needs the OS**: command-line arguments, reading
  files, a 256 MB thread, exit codes. The wasm build compiles **only the
  library**, so none of that is ever compiled for the browser.
- The interpreter is written once and used by both. A bug fixed in the
  library is fixed in the CLI and the playground at the same time.

Details of the change:

- The `mod ...;` lines moved from `main.rs` to `lib.rs`. Modules `main.rs` uses
  became `pub mod` (it is now *outside* the library, so it can only see public
  things). The rest stay private.
- `main.rs` now starts with `use framyr::environment::Environment;` etc. instead of
  `use crate::...`. `crate` means "this crate"; `framyr` is the library's
  name.
- `CliError` and its `exit_code` went from `pub(crate)` to `pub` in
  `src/errors.rs`, for the same reason.
- `Cargo.toml` got:

  ```toml
  [lib]
  name = "framyr"
  crate-type = ["cdylib", "rlib"]
  ```

  - `name = "framyr"`: what `main.rs` imports, and the file names in `pkg/`.
    (The package is still called `rust`, so the CLI binary is still
    `target/release/rust`, and `./run` and the tests did not change.)
  - `rlib`: the normal Rust library format; `main.rs` links against it.
  - `cdylib`: a "C-compatible dynamic library", a standalone artifact with no
    Rust-only metadata. For the wasm target this is what produces the `.wasm`
    file. `wasm-pack` requires it.

## 5. Capture mode: output without a terminal or files

### The concept: one exit point for output

Before, output left the interpreter in three different places, each calling
the OS directly. The fix routes all of it through **one method on
`Environment`**, and that method decides where the text goes:

```
             print(x)          top-level element         render(...)
                 │                     │                      │
                 └────────► env.write_line(text) ◄────────────┘ (html: env.set_rendered_html)
                                       │
                     ┌─────────────────┴──────────────────┐
              capture is None                      capture is Some(...)
              (CLI)                                (playground)
                     │                                    │
               println!(text)                  push text into a String
```

The interpreter code that *produces* output no longer knows or cares where it
ends up. That decision lives in one place. This is a common design idea
(sometimes called separating *what* from *where*, or "dependency inversion" in
its bigger form). Here it is just an `Option`.

### The code

`src/environment.rs`:

- New field on `Environment` (line 101):
  ```rust
  capture: Option<Capture>,
  ```
  `None` = CLI (the default, so every existing constructor behaves as before);
  `Some` = playground.
- New struct (line 107):
  ```rust
  pub struct Capture {
      pub output: String,        // every printed line
      pub html: Option<String>,  // the page render() built, if it ran
  }
  ```
- `Environment::capturing()` (line 154): a fresh environment with capture on.
- `write_line(text)` (line 167): the single exit point. `Some` → append to
  `capture.output` plus `\n`; `None` → `println!`.
- `set_rendered_html(html)` (line 178): stores render's page in the capture.
- `take_capture()` (line 184): hands the collected output back when the run ends.
- The two `println!` calls in `execute` (bare-expression values, top-level
  elements) became `self.write_line(...)` (lines 251, 260).

`src/natives.rs`: `print` is a native, and natives had no access to the
environment, so it could not call `write_line`. `Native::call` gained an
`env: &mut Environment` parameter (line 43), and `print` now does
`env.write_line(...)` (line 54). The one call site passes `self`
(`environment.rs:398`).

`src/render.rs`: `render_element` used to require a source path (to name the
`.html` file) and then write the file. Now:

```rust
let source = if env.is_capturing() { None } else { /* source path, or the old error */ };
...
match source {
    Some(source) => write_document(&html, &source, line)?,  // CLI: write the file
    None => env.set_rendered_html(html),                    // playground: keep it
}
```

The CLI path is identical to before. The 429 lab tests passing confirms that.

Files: `stylesheet(src = ...)` and `script(src = ...)` were **not** changed.
They still call `std::fs::read_to_string`. On `wasm32-unknown-unknown` that
always fails, so the playground gets the normal error `Cannot read file 'a.css'.`
No special case was needed.

### The entry point: `run` in src/lib.rs

```rust
pub fn run(source: &str) -> RunResult {
    let mut env = Environment::capturing();
    let result = run_source(source, &mut env, 1, false);   // same function the CLI uses
    let capture = env.take_capture();
    RunResult {
        html: capture.html,
        output: capture.output,
        error: result.err().map(|error| error.to_string()),
    }
}
```

`run_source` (`src/runner.rs`) is the scan → parse → execute pipeline the CLI
already used for `./run file.fmyr`. The playground does not get its own copy of the
pipeline. The `print_values` argument is `false`, so it behaves like running a
file, not like the REPL.

`RunResult` maps one-to-one to what the page shows:

| Field | Type | Page shows it in |
|---|---|---|
| `html` | `Option<String>` | the Preview iframe (`None` if `render` never ran) |
| `output` | `String` | the console panel |
| `error` | `Option<String>` | the console panel, in red (`None` on success) |

If a program prints and *then* fails, `output` keeps what was printed and
`error` holds the message, just like the terminal.

## 6. The bridge: wasm-bindgen

Section 2 said only numbers cross between JS and wasm. But `run` takes a
`&str` and returns a struct of strings. **`wasm-bindgen`** is the crate that
closes that gap. It is the one new dependency.

### What the attributes do

```rust
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter_with_clone))]
pub struct RunResult { ... }

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn run(source: &str) -> RunResult { ... }
```

- `#[wasm_bindgen]` on a function: "export this to JavaScript". It generates
  a hidden wrapper that receives numbers (pointer + length), rebuilds the `&str`
  from linear memory, calls your `run`, and hands the result back as a number.
- `#[wasm_bindgen(getter_with_clone)]` on a struct: "make this a JS class with
  property getters". `getter_with_clone` is needed because the fields are
  `String`s: reading `result.output` in JS **copies** the string out of wasm
  memory, so Rust keeps ownership of its own copy.
- `#[cfg(...)]` / `#[cfg_attr(condition, attr)]` is **conditional compilation**.
  `cfg_attr` means "apply this attribute only when the condition is true".
  When building the CLI (x86-64), `target_arch = "wasm32"` is false, so
  the attributes vanish and the CLI never compiles or links wasm-bindgen.
  (That is why rust-analyzer greys out line 22 and says "inactive code". It is
  analysing the x86-64 build.)
- In `Cargo.toml`:
  ```toml
  [target.'cfg(target_arch = "wasm32")'.dependencies]
  wasm-bindgen = "0.2"
  ```
  the dependency itself is also only downloaded/compiled for the wasm target.

### What actually happens when JS calls `run(code)`

Everything below is generated code in `pkg/framyr.js`. You never write it,
but it helps to know what it does:

```
JavaScript                                     WebAssembly (linear memory)
──────────                                     ───────────────────────────
run("print(1)")
  │ 1. encode the JS string as UTF-8 bytes
  │ 2. ask Rust's allocator for space ─────────► __wbindgen_malloc(len) → ptr
  │ 3. copy the bytes into memory[ptr..]  ─────► [p r i n t ( 1 ) ]
  │ 4. call the export with two numbers ───────► run(ptr, len)
  │                                                 rebuild &str, run_source(...),
  │                                                 build RunResult in memory
  │ 5. get back one number ◄──────────────────── pointer to the RunResult
  │ 6. wrap it: new RunResult(pointer)
  ▼
result.output   → calls a getter export, which copies the String's bytes
                  back out and decodes them into a JS string ("1\n")
result.free()   → tells Rust to drop the RunResult (frees its memory)
```

Two consequences:

- **A `RunResult` in JS is a handle**, a small object holding a pointer into
  wasm memory. The real data lives on the Rust side. Call `result.free()` when
  you are done reading it. (The glue also registers a `FinalizationRegistry`,
  so the browser's garbage collector frees forgotten ones eventually. But
  "eventually" has no guarantee, so free it yourself.)
- **Crossing the boundary costs copies**, but only twice per run (the
  source in, the results out). The interpreting itself happens entirely inside
  wasm, which is why it is fast.

## 7. The build tool: wasm-pack

`wasm-pack` (installed with `cargo install wasm-pack`, lives in `~/.cargo/bin`)
runs the whole pipeline with one command:

```sh
wasm-pack build --target web
```

What it does, in order:

1. `cargo build --lib --release --target wasm32-unknown-unknown`: compiles the
   library to a raw `.wasm` (in `target/wasm32-unknown-unknown/release/framyr.wasm`).
2. Runs the **wasm-bindgen CLI** on it: reads the `#[wasm_bindgen]` markers,
   writes the JS glue (`framyr.js`) and TypeScript types (`framyr.d.ts`), and
   emits the final `framyr_bg.wasm`.
3. Runs **`wasm-opt`** (an optimizer from the Binaryen project) to shrink it.
4. Writes a `package.json`, so `pkg/` is a ready-made npm package.

`--target` picks the style of the JS glue, which depends on who loads it:

| `--target` | Loads the `.wasm` with | Use for |
|---|---|---|
| `web` | `fetch()` + an `init()` you call | **the website** (plain `<script type="module">`, workers, Vite, ...) |
| `nodejs` | Node's `fs`, loads immediately | testing in Node (what section 9 used) |
| `bundler` | your bundler (webpack etc.) | projects whose bundler supports wasm imports |

It is a release build by default (`--dev` makes a debug one, see section 11).

## 8. Where everything is

In this repo:

| Path | What | Committed? |
|---|---|---|
| `src/lib.rs` | library root + `run` / `RunResult` (the JS-facing API) | yes (new) |
| `src/main.rs` | the CLI, now importing from `framyr::` | yes |
| `src/environment.rs` | capture mode (`Capture`, `write_line`, ...) | yes |
| `src/natives.rs`, `src/render.rs` | output routed through capture mode | yes |
| `Cargo.toml` | `[lib]` section + wasm-only `wasm-bindgen` dependency | yes |
| `pkg/` | **build output** of `wasm-pack build` | **no**: `pkg/.gitignore` (written by wasm-pack) ignores it; rebuild any time |
| `target/wasm32-unknown-unknown/` | cargo's intermediate wasm build | no (`/target` is ignored) |

Inside `pkg/` (after `wasm-pack build --target web`):

| File | Size | What it is | Does the website need it? |
|---|---|---|---|
| `framyr_bg.wasm` | ~207 KB | **the interpreter itself**, compiled | **yes** |
| `framyr.js` | ~10 KB | JS glue: `init()`, `run()`, the `RunResult` class, string copying | **yes** |
| `framyr.d.ts` | ~2 KB | TypeScript types for `framyr.js` | **yes**: the site is TypeScript |
| `framyr_bg.wasm.d.ts` | ~1 KB | types for the raw exports | no |
| `package.json` | | makes `pkg/` an npm package (name is `rust`, from Cargo) | only for the npm route |
| `README.md` | ~59 KB | a copy of this repo's README, for npm | no |
| `.gitignore` | | contains `*` so git ignores `pkg/` here | no |

## 9. What was tested

- **CLI unchanged:** labs 0–5 pass 1/41/48/56/57/226 (429 total), the same counts as
  before. `cargo fmt --check` and `cargo clippy --all-targets` are clean.
- **Library compiles for wasm:** `cargo build` and `cargo clippy` with
  `--target wasm32-unknown-unknown`, with no warnings.
- **Runs in wasm:** a `--target nodejs` build was loaded in Node and called:

  | Program | `output` | `error` | `html` |
  |---|---|---|---|
  | `examples/native-components.fmyr` | `""` | none | the same page the CLI writes |
  | `print("hi")` then `print(1 + "a")` | `"hi\n"` | `[line 2] Runtime error: Operands must be two numbers or two strings.` | none |
  | `let = 3` | `""` | `Error at '=': Expected variable name after 'let'` | none |
  | `div() { "x" }` (top level) | the element's HTML | none | none |
  | `stylesheet(src = "a.css")` inside render | `""` | `Cannot read file 'a.css'.` | none |
  | recursion to depth 999 | `"0\n"` | none | none |
  | unbounded recursion | `""` | `Stack overflow.` (Framyr's own limit) | none |
  | `print("alive")` right after that | `"alive\n"` | none | none |

Why the recursion tests matter: the CLI runs on a thread with a 256 MB stack
(`main.rs`), because each Framyr call uses several Rust stack frames and 8 MB
was not enough for 1000 calls. **That thread code does not exist in the wasm
build.** Wasm has its own stack, inside linear memory and much smaller (1 MB
by default). The test shows a release build still reaches Framyr's 1000-call
limit and reports the clean `Stack overflow.` error instead of crashing.

## 10. Moving it to the website repo

### The idea

The website repo never needs the Rust source. It needs the **built output**:
`framyr.js` + `framyr_bg.wasm` (+ `framyr.d.ts` for types). You use them the way you use any library:
you don't put your site inside React's repo, you install React's built files.

Why not let Vercel build it? Vercel's build machines have Node, not Rust, so
they cannot run `wasm-pack`. The `.wasm` has to be built here (or by a GitHub
Action) and handed over.

### How the files get there: the sync workflow

The website is `d3nzus/framyr-site` (Vite + React + TypeScript), deployed to
framyr.vercel.app. `.github/workflows/sync-playground.yml` in this repo keeps it
up to date:

1. Runs when `lab-tests` passes on `main` (or by hand from the Actions tab).
2. Builds with `wasm-pack build --target web`.
3. Checks out the website repo using the `WEBSITE_TOKEN` secret (a classic
   token with the `public_repo` scope, from a collaborator on that repo).
4. **Deletes `src/framyr-wasm/` entirely**, then copies in `framyr.js`,
   `framyr_bg.wasm`, and `framyr.d.ts`. Deleting first means a file the build
   stops producing cannot linger. (It also removes `public/framyr/`, the
   files' first location.)
5. Commits and pushes if anything changed. Vercel sees the push and redeploys.

**`src/framyr-wasm/` is generated: never put hand-written files in it**, because the
next sync deletes them. The playground's own code goes next to it, e.g. in
`src/playground/`.

Why `src/` and not `public/`:

- The site's `tsconfig.json` only includes `src`, so `framyr.d.ts` is read
  only from there. That type-checks `run()` and `RunResult` during the site's
  `npm run build` (`tsc --noEmit && vite build`).
- Vite bundles what `src/` imports. It sees `new URL('framyr_bg.wasm',
  import.meta.url)` inside `framyr.js`, copies the wasm into `dist/assets/` with
  a content hash in its name (`framyr_bg-C1DwHltD.wasm`), and rewrites the URL.
  Files in `public/` are served as-is and cannot be imported from `src/` code.

To do the same by hand (e.g. to test a local interpreter change):

```sh
wasm-pack build --target web
rm -rf <website-repo>/src/framyr-wasm && mkdir -p <website-repo>/src/framyr-wasm
cp pkg/framyr.js pkg/framyr_bg.wasm pkg/framyr.d.ts <website-repo>/src/framyr-wasm/
```

The npm package route was considered and not chosen: it needs an npm account,
a package name, a version bump per release, and Dependabot to reach the site.

### The website code

Three pieces, in TypeScript for the Vite site. A simpler version of (a) (no
`try`/`catch`) and the `new Worker(new URL(...))` line from (b) were run in the
site's real build (`npm run build`) and in headless Chromium: `print("hello from wasm")`
plus a `render` came back as `{ html: "<!DOCTYPE html>…<h1>Hi</h1>…",
output: "hello from wasm\n", error: null }`.

**(a) A Web Worker that owns the interpreter: `src/playground/framyr.worker.ts`.**
A *Web Worker* is JavaScript running on a separate thread. If a program loops
forever (`while (true) {}`), only the worker freezes, and the page can kill it.
Without a worker, an infinite loop freezes the whole tab.

```ts
// Runs Framyr off the main thread so an infinite loop cannot freeze the page.
import init, { run } from '../framyr-wasm/framyr.js'

export type RunMessage = { html: string | null; output: string; error: string | null }

const ready = init() // fetches and compiles framyr_bg.wasm once

self.onmessage = async (event: MessageEvent<string>) => {
  await ready
  let message: RunMessage
  try {
    const result = run(event.data)
    // read everything out of wasm memory, then release it
    message = {
      html: result.html ?? null,
      output: result.output,
      error: result.error ?? null,
    }
    result.free()
  } catch (crash) {
    // a Rust panic surfaces here as a JS exception; it is a bug in the interpreter
    message = { html: null, output: '', error: `Interpreter crashed: ${crash}` }
  }
  self.postMessage(message)
}
```

The import says `framyr.js`, but TypeScript reads the types from
`framyr.d.ts` beside it, so `result.ouput` (typo) fails the build.

**(b) The page logic: start the worker, send code, enforce a time limit.**

```ts
import type { RunMessage } from './framyr.worker'

const TIME_LIMIT_MS = 3000

// Vite turns this into a separate bundled worker file
function startWorker(): Worker {
  return new Worker(new URL('./framyr.worker.ts', import.meta.url), { type: 'module' })
}

let worker = startWorker()

export function runCode(source: string, show: (message: RunMessage) => void) {
  const timer = setTimeout(() => {
    worker.terminate()       // kill the stuck run
    worker = startWorker()   // fresh interpreter for next time
    show({ html: null, output: '', error: 'Stopped: the program ran longer than 3 seconds.' })
  }, TIME_LIMIT_MS)

  worker.onmessage = (event: MessageEvent<RunMessage>) => {
    clearTimeout(timer)
    show(event.data)
  }
  worker.postMessage(source)
}
```

**(c) Showing the result: a sandboxed iframe.** In React, roughly:

```tsx
<iframe sandbox="allow-scripts allow-modals" srcDoc={result.html ?? ''} />
<pre>{result.output}{result.error}</pre>
```

- `srcDoc` puts an HTML string straight into the iframe; no file needed.
- `sandbox` puts the iframe's content in a **separate, untrusted origin**, so a
  visitor's `script` / `on_click` code cannot read your site's cookies or
  change your page. `allow-scripts` lets their JS run at all;
  `allow-modals` lets `alert(...)` work (the `examples/interactive.fmyr` demo
  uses it). **Never add `allow-same-origin` together with `allow-scripts`**:
  that combination lets the iframe remove its own sandbox.

### Trying it locally

In the website repo: `npm run dev` (Vite dev server), or `npm run build` then
`npm run preview` to test the production bundle. Workers and ES modules do not
load from `file://`, so always go through one of these.

## 11. Limits and gotchas

| Issue | What happens | Handled by |
|---|---|---|
| Infinite loop | `run()` never returns | the worker + time limit (section 10b) |
| `stylesheet(src=)` / `script(src=)` | `Cannot read file '...'` error | intended: no files in the browser. Use inline `style() { "..." }` |
| Rust panic (an interpreter bug) | wasm "traps"; JS gets an exception like `RuntimeError: unreachable` | the `try/catch` in the worker |
| Forgetting `result.free()` | memory is held until the garbage collector gets to it | call `free()` after reading |
| Debug build (`wasm-pack build --dev`) | **not tested**: debug builds use bigger stack frames, so deep recursion might overflow wasm's 1 MB stack before the 1000-call limit | use the default release build for the site |
| `lang="html"` in the output | a page without `lang = ...` gets `<html lang="html">`, the same as the CLI | not changed here. Probably a wrong default, worth a separate issue |
| CI | only builds the CLI; nothing checks the wasm build still compiles | could add a `cargo build --lib --target wasm32-unknown-unknown` step |
| Interpreter changes | reach the site automatically once `lab-tests` passes on `main` | the sync workflow (section 10) |

## 12. Glossary

- **WebAssembly (wasm):** a binary instruction format browsers run at near-native
  speed; a compile target for languages like Rust.
- **Target triple:** the platform a compiler builds for, e.g.
  `wasm32-unknown-unknown`.
- **Linear memory:** the single byte array a wasm module uses as its whole memory.
- **Library crate / binary crate:** `lib.rs` (code to be used) vs `main.rs`
  (an executable).
- **rlib / cdylib:** Rust-only library format / standalone library format (the
  one that becomes the `.wasm`).
- **Conditional compilation (`cfg`, `cfg_attr`):** code or attributes included only
  for certain targets or settings.
- **wasm-bindgen:** generates the glue that lets JS and Rust exchange strings and
  structs, not just numbers.
- **wasm-pack:** builds, binds, optimizes and packages the crate into `pkg/`.
- **Glue code:** the generated `framyr.js` that loads the `.wasm` and converts
  values at the boundary.
- **Web Worker:** JavaScript on a background thread; can be terminated.
- **Sandboxed iframe:** an embedded page with restricted powers and its own
  untrusted origin.

## 13. Check your understanding

Try answering these without looking. They are the questions a reviewer is likely
to ask.

1. Why can't the browser run `target/release/rust` directly?
2. Which three places used to send output to the OS, and what do they call now?
3. Why does `main.rs` not get compiled into the `.wasm`, and why does that
   matter for the 256 MB thread?
4. What would break if `RunResult` used `#[wasm_bindgen]` without
   `getter_with_clone`?
5. `run()` receives a JS string. Describe the steps that get it into a Rust `&str`.
6. Why does `stylesheet(src = "a.css")` fail in the playground even though no
   code checks for "am I in a browser?"
7. Why does the website repo commit `framyr_bg.wasm` instead of building it on
   Vercel?
8. What does the Web Worker protect against, and why can't a `try/catch` do the
   same job?
9. Why is `allow-scripts` + `allow-same-origin` on the iframe dangerous?
