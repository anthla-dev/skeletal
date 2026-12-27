# Security

Skeletal is a set of static files. **Run** and the test cases compile and run C++ in the visitor's browser. There is no server of Skeletal's own and no account. Nothing is saved: code, test cases, files and settings exist only while the page is open, and each visit deletes anything that versions before 24 December 2026 stored in the browser.

The terminal and **Check with GCC** are the exceptions: `g++` and the programs it builds run on Compiler Explorer (`godbolt.org`), a free public service, so what they compile and run leaves the machine. Until a terminal command or that button is used, the page makes no request to any site but Skeletal's own.

## What protects what

- **Programs run in a sandbox inside the sandbox.** For **Run**, compiled C++ is WebAssembly run in a Web Worker. All it can call is Skeletal's own small system (`crates/system`), which has standard input, output and error, clocks and random numbers: no network and no page. A worker may run several programs one after another, but each gets a memory and a system of its own, so none can see what another left. A checker or an interactor also gets the files of its case, and only in memory. The memory limit is set in the program itself (`--max-memory` at link time, plus the stack). A run that passes its time limit has its worker terminated, and output stops at 64 MB.
- **The compiler is sandboxed the same way.** Clang runs as WebAssembly in a worker, on the same small system as the programs. The only files it sees are the source, the files it includes, Clang's own headers and libraries, `testlib.h` and `pb_ds` if the code asks for them, and the precompiled `bits/stdc++.h`, which the build makes with the same compiler.
- **Security headers** (`public/_headers`, also served by `vite preview`):
  - `Content-Security-Policy`: nothing is allowed unless listed. Scripts, workers and fonts load only from Skeletal itself, and requests go only to Skeletal and `https://godbolt.org`; `'wasm-unsafe-eval'` allows WebAssembly, but there is no `eval` and there are no inline scripts; `frame-ancestors 'none'` keeps other sites from framing the page. Inline styles are allowed because Monaco needs them. A test in `crates/site/src/site_headers.rs` fails if the policy changes at all, and every end-to-end test fails if the page breaks it.
  - `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Embedder-Policy: require-corp` and `Cross-Origin-Resource-Policy: same-origin`, so no other site's window or resource shares the page's process.
  - `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, and a `Permissions-Policy` that turns off the camera, microphone, location, payment and device APIs.
- **Output in the terminal**, from g++ or a program, can contain escape sequences, as in any terminal. Hyperlinks a program prints (OSC 8) open only if they are `http:` or `https:` links, after a confirmation, in a new tab with no link back to Skeletal. xterm.js is used without its clipboard add-on, so no escape sequence can write to the clipboard, and its window-manipulation reports stay off. What the terminal answers when a program asks for a colour or a setting is dropped, so a program can't type at the prompt.
- **Problem files are only read.** Someone can send you a problem file, so opening one checks every field, holds it to the limits below and leaves out the rest. It puts the code in the editor and never runs it.
- **A link can bring a problem, but never code.** Anyone can make a `#import=…` link, which is what the bookmark opens. Skeletal takes only text from it: the name, the limits and the samples, held to the limits below. It doesn't run anything. The part after `#` never reaches a server, and Skeletal removes it from the address right away. The bookmark itself reads one problem's text on the page where it is clicked, and opens that link.
- **No HTML from data.** Nothing user-supplied is inserted as HTML. Monaco's bundled DOMPurify is replaced with the npm release (`vite.config.js`).
- **What strangers write is read in Rust.** Programs, their output, compiler messages, problem pages, import links and answers from Compiler Explorer are read by the engine in `crates/`. Safe Rust rules out memory mistakes, and only `crates/door`, `crates/runner` and `crates/builder` may use `unsafe`, for the few calls that pass an address to or from JavaScript. For the page, `wasm-bindgen` makes such calls. A mistake of another kind stops the engine with an error, and never the browser. The engine is WebAssembly as well, so it can't reach more than the page gives it.
- **Dependencies**, Wrangler included, are locked in `package-lock.json`, and `.npmrc` keeps their install scripts from running. The engine's are locked in `Cargo.lock`, with their hashes. Only 17 of them end up on the site: `serde`, `wasm-bindgen` and `futures`, and what these need. The others build or test the engine. Cargo can't keep their build scripts and macros from running, so those do run on the machine that builds. On 27 December 2026, `npm audit` and a comparison of `Cargo.lock` with the advisories on [OSV](https://osv.dev) found no known vulnerabilities.

## The terminal, Check with GCC and Compiler Explorer

- **What is sent.** A compile sends the file being compiled, the editor files it `#include`s (found by following `#include "…"` lines), and the flags typed after `g++`. A run sends the same, plus the input: the file after `<`, or what was typed before Ctrl+D. **Check with GCC** sends `main.cpp`, the files it `#include`s and the input of the one case it is pressed on. Other files, the other test cases, expected outputs and the settings are never sent. Nothing is sent until a command compiles or runs, or the button is pressed.
- **How it is sent.** Each compile, run or check is one HTTPS request to `https://godbolt.org/api/compiler/<version>/compile`, where the version is `g162`, `g142` or `g132`, without cookies or a referrer, and with `allowStoreCodeDebug` off, which asks Compiler Explorer not to keep the code for debugging. Compiler Explorer may still cache builds and results, and its own privacy policy applies to what it receives, including the visitor's IP address.
- **Where it runs.** Compiler Explorer compiles and runs programs in its own sandbox (nsjail), on its machines. A program can do there whatever Compiler Explorer allows any visitor's program to do; nothing it does reaches the visitor's machine except its output.
- **What comes back** is only text: what g++ and the program printed, the exit code and the run time. The terminal shows it through the same xterm.js protections as above, and writes it to a file only when the command says `> FILE`. A case shows it as plain text. An answer that isn't in Compiler Explorer's form is refused.
- **Failures are shown.** If godbolt.org can't be reached, is busy, or turns a request down, the terminal or the case says so. **Run** doesn't depend on it.

Not covered, and worth knowing:

- Compiler Explorer is a third party, so code compiled there is only as private as Compiler Explorer keeps it. Code that must not leave the machine belongs in **Run**.
- Compiler Explorer's API is free and has no published limits; it may add rate limits or require authentication later, and the terminal would then report the refusal.

## Limits

| What | Limit |
| --- | --- |
| Time limit, memory limit | 100 ms to 10 s, 16 MB to 1024 MB |
| Test cases | 20, each input and expected output up to 8 MB |
| Files | 50, up to 4 MB each and 32 MB in all |
| Program output | 64 MB per run with **Run**, and the last 256 KB of standard error; 32 KB in the terminal and with **Check with GCC**, which is what Compiler Explorer keeps |
| A terminal command | 16 KB; longer pastes are refused with a note |
| Name of a downloaded file | 100 characters |
| A problem file | 256 MB |

## Audit of December 2026

The audit covered every path that reads text the user, a saved file or a running program controls. It added fuzz tests (`src/core/fuzz.test.ts`, and now in most of `crates/` too) and browser stress tests. These were found and fixed:

1. **A file named `constructor` or `toString` broke the page for good.** File lookups used `name in files`, which also finds names every object inherits. `code constructor` opened a tab whose content was a function, and the page went blank. The open tab was remembered, so it stayed blank after a reload. Lookups now check the file's own name only.
2. **A file named `__proto__` was silently lost.** Assigning that name changes an object's prototype instead of adding a key. The name is now refused.
3. **Terminal links could run script.** xterm.js's default handler opens any address a program prints, `javascript:` included, in a window that shares Skeletal's storage. Only web links open now.
4. **No content security policy, and the page could be framed.** Both are now set by the headers above.
5. **Breadcrumbs could freeze the editor.** Long runs of calls or keywords before a `{` made the matching take 2 to 8 seconds, on every cursor move. The code is now read once from start to end, so the time only grows with its length.
6. **Pasting at the terminal prompt took quadratic time.** Each character rebuilt the whole line. Pasted text is now handled as one piece, commands are capped at 16 KB, and very long lines aren't written to the remembered history.
7. **Sizes had no ceiling.** A 32 MB test case made the browser run out of memory, and 50 files of 4 MB were saved whole on every keystroke. The limits above now apply when typing, pasting and writing from the terminal.

Not changed, and worth knowing:

- The workflows pin their GitHub Actions to commit hashes, so a moved tag can't change what runs. The Cloudflare token is given only to the step that uploads the finished build, and pull requests from forks and Dependabot never receive it.

## Reporting a problem

Please report security problems privately to the repository's owner rather than in a public issue.
