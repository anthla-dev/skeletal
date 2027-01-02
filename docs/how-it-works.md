# How it works

The code has no comments, so this page keeps the reasons behind it.

## Layers

```
engine ← shared ← workers
engine ← shared ← page
```

| Folder | What goes there | What it may import |
| --- | --- | --- |
| `crates/` | Nearly everything, in Rust: the page and its state, what builds, changes or runs a program, and what decides a verdict. And `crates/site` and `crates/manual`, which build the site and its documentation, and `crates/conventions`, which checks the rules for the code | Other crates and `cpp/` |
| `cpp/` | The C++ that becomes a part of the visitor's own program. And the examples of a checker and an interactor | |
| `src/engine/` | What is made from `crates/`: the modules, the script between the page and its module, and the constants that scripts need | Only `page/browser.js` |
| `src/shared/` | What the page and the workers both need | `engine/` |
| `src/workers/` | Clang, clangd, and running programs | `engine/` and `shared/` |
| `src/page/` | What only a script can do for the page: Monaco, xterm.js, starting workers | `engine/`, `shared/` and those libraries |

The tests of `crates/conventions` check these rules, as a part of `npm run test:rust`. They also allow no import cycles, no unused exports, no comments, no browser storage outside `page/old-saves.js`, and no snake_case in scripts. Each failure says what to do instead. For all of that it is enough to tell code, quoted text and comments apart, which takes 200 lines of Rust for the seven kinds of files here. A real parser for scripts would bring 81 crates and take 17 s to build. On 1,300 scripts from npm and 5,000 Rust files from crates.io, this one found the same comments as the real ones, except for one that was inside another.

## The engine

`cargo site engine` builds three WebAssembly modules from `crates/`:

- **The page's module** is the page itself: its state, what it shows, and what happens between a click and an answer. It is 740 KB, or 256 KB to download. Nothing on the page can be used without it, so `index.html` preloads it.
- **The runner** is what a worker needs to run a program. It is 357 KB, or 120 KB to download, and comes with the first build.
- **The builder** is what a worker needs to run Clang. It is 194 KB, or 68 KB to download, and comes before the files of the compiler.

At first there was one module, so everyone had to load the runner's part before the page could open.

| Crate | What it does |
| --- | --- |
| `common` | The limits, and how JavaScript measures text and writes numbers, since both sides have to agree |
| `source` | Reads C++, and what the compiler says about it |
| `rewrite` | Changes a compiled program: the stack check, the empty page at address 0, the copy for deep recursion, and the copy that says where it is. It also splits Clang |
| `system` | The system that a WebAssembly program sees, with files, streams and clocks as WASI defines them. The visitor's programs run on it, and so do Clang and its linker |
| `sandbox` | One run of a visitor's program: the files and pipes it gets, how it ends, and the report about it |
| `toolchain` | The flags of the compiler, the files it needs, and the steps from code to a program |
| `pipe` | The ring buffers and the transcript of interactive problems |
| `judge` | Compares the output, picks the lines to show, and decides the verdict |
| `locate` | Finds the line of a crash, and the lines that took the time |
| `statement` | Reads a Codeforces problem from its text or from an import link |
| `explorer` | What Compiler Explorer is asked, and what it answers |
| `terminal` | The terminal's shell |
| `problem` | A problem and its files: how they change, what fits, and how they are saved |
| `services` | What the page does between a click and an answer: the queue of the compiler, the runs, the checks while typing, clangd, Compiler Explorer |
| `interface` | The state of the page, what each click does, and what the page shows |
| `view` | A tree of elements, what to change on the page to get from one to the next, and how to write one as HTML |
| `browser` | What the crates above need from a browser, and a stand-in for it |
| `page` | Starts the interface |
| `probe` | Lets the tests in a browser use `services` without the interface |
| `runner` | What a worker can ask them about running a program |
| `builder` | What a worker, or the build of the site, can ask them about compiling one |
| `door` | How a worker's script hands texts and bytes to its module, and gets an answer |

- **Two doors.** A WebAssembly function takes only numbers, so something has to turn them into texts and objects.
  - For the page's module, `wasm-bindgen` writes a script that does it, `src/engine/page.js`. The module works with elements, events, workers and promises, and all of that would be a lot to write by hand. Of our own scripts it calls only `src/page/browser.js`.
  - The runner and the builder have a small door of our own (`crates/door`). A script asks for memory with `reserve`, puts a text, a file or some JSON there, calls the function, and reads the reply at `replyAddress`. A visitor's program calls functions of these modules directly, so their names and types have to stay as they are. `src/workers/system.test.js` compares what they offer with what their scripts use.
- **System calls.** The runner and the builder have them with the signatures that WASI gives them, so a program calls the module itself, with no JavaScript in between. Their names start with `wasi.`, and a program is offered only those. C++ can import any function by its name, so with all of the runner's functions a program could call `report` and have the page believe that it was done. A module can't reach the memory of another, so what a call reads or writes in the program's memory goes through `src/workers/system.js`. It copies up to 32 bytes one by one, because making views of both memories takes longer. A million lines printed with `endl` take 0.7 s that way and 0.9 s with views. It also stores its view of a whole memory only when that memory has grown. Doing that on every call made those lines 8% slower, because V8 then can't treat the view as fixed.
- **Mistakes that don't compile.** In `rewrite`, an index of a function, of a type and of a global are three types, and each has one for before the change and one for after it. In `system`, each field of a WASI record is held against the size of that record while compiling, and so are the limits in `common` against each other. A pipe that was closed can't be used, because closing takes it away.
- **`unsafe`.** Only `door`, `runner` and `builder` may use it, for the calls that pass an address. Every other crate forbids it. Clippy also refuses `unwrap`, `panic!` and indexing outside of tests, because strangers write most of the input. If the engine fails all the same, it throws a JavaScript error with the reason.
- **Size against speed.** Only the crates with loops over much data are built for speed (`profile.release` in `Cargo.toml`), and everything else to be small. That makes the page's module 13% smaller than Rust's other setting for size, and nothing on the page measurably slower.

## The services

`crates/services` does what the page does between a click and an answer. Most of that is waiting: for a worker, a timer, a server. So each service is an `async` function that says in order what happens, and stopping one means dropping it. Its worker ends then, its request is cancelled, and its timers are gone, and none of that needs code of its own.

- **One layer for the browser.** The services know the browser only through `crates/browser`, which has the few things that they need. Outside of a browser, the same crate is a stand-in. There a worker is a function that the test writes, and the clock jumps to the next timer. So all tests of the services together, some with waits of a minute, take 10 ms, and they always find the same order of events.
- **One kind of message.** To and from every worker goes the same envelope (`Message`). It has a text, which is mostly JSON, and beside it what JSON can't hold: a compiled module, shared memories, and letters, each of them a text or bytes.
- **Large texts stay where they are.** A test case can have 8 MB. The page hands over only a reference to each text (`Text`), and a case goes on to the worker as that. A text is copied into the module's memory once something reads it. For the code, that is after a pause in typing (`Draft`), because reading it for every key took 90 ms with 8 MB of headers. Only clangd needs it sooner.
- **What a browser may leave out** has to be an `Option` in `crates/browser`. Otherwise the script that `wasm-bindgen` wrote fails on `undefined`, and Rust never hears of it. The error for a worker whose script is missing has no message, and a run then waited forever.
- **What is shown is up to the interface.** A service tells what it finds as events (`RunEvent`, `HelpEvent`), and `crates/interface` makes the state of the page from them.
- **Starting workers** is left to `src/page/workers.js`. Vite finds the scripts of workers only where a script starts them.

## The interface

`crates/interface` is everything that the visitor sees, except for the insides of the editor and the terminal. One struct, `App`, has the whole state. What a click does is a method that changes it (`actions/`), and what the page then looks like is a function of it (`views/`), which returns a tree of elements. `crates/view` compares that tree with the one before, and changes on the page only what is different.

- **State in one place.** What follows from something else is worked out when it is needed, so there is nothing to keep in step. Answers of workers and servers come in as changes like any other (`Link::update`), one after the other.
- **No library.** The page used to be made with React, and there are libraries for Rust that do the same. Before the choice, the same page with twenty cases was written with each of them:

  | | To download | First drawing | One case changes | All of them | A key | Crates |
  | --- | --- | --- | --- | --- | --- | --- |
  | Our own | 19 KB | 4 ms | 0.12 ms | 0.4 ms | 0.09 ms | 20 |
  | Sycamore | 36 KB | 6 ms | 0.05 ms | 0.5 ms | 0.02 ms | 36 |
  | Leptos | 50 KB | 8 ms | 0.05 ms | 0.5 ms | 0.04 ms | 180 |
  | Yew | 54 KB | 10 ms | 0.27 ms | 0.7 ms | 0.19 ms | 92 |
  | React | 57 KB | 9 ms | 0.11 ms | 0.6 ms | 0.04 ms | |

  Sycamore and Leptos know what a change affects, and don't have to compare. But nobody can notice a tenth of a millisecond, while everyone waits for the download. And `crates/view` has only 700 lines.
- **Cases are drawn only when they change** (`memo` in `crates/view`), since one can have 64 KB of output to show. Everything else is made again after each change. A key in one of twenty judged cases takes 0.8 ms of script that way, and took 1.7 with React.
- **Text boxes belong to the visitor.** `crates/view` writes into one only if its text has changed in the state, or right after the visitor did something there. Otherwise a redraw between a click on a switch and the news that it changed would switch it back.
- **The editor and the terminal** are drawn by their libraries, in elements that `App` makes once and that the tree only puts in their place (`hold`). After each drawing, `tell_editor` compares what the editor shows with what it should show, and hands over only the difference.
- **What clangd says** is read in the one form that this version of it uses. For most answers the protocol allows several, and reading them all took 32 KB of code that never ran.
- **Tests as a visitor.** The tests draw the page into the stand-in of `crates/browser`. Those in `tests/visits/` click and type there, find what they need by its role and its name, and look at what is shown. All 75 together take two seconds, so even small details have one.

## The build

`crates/site` makes what the site needs next to its own code. `cargo site` is short for running it (`.cargo/config.toml`), and the npm scripts do that.

| Command | What it does |
| --- | --- |
| `cargo site engine` | Writes the HTML of both pages. Builds the three modules of the engine, writes the script of the page's and the constants that scripts need, takes the zstd decoder out of its package, and makes the font of the icons. What only an earlier version made is removed. That's all that the tests in Node need. |
| `cargo site probe` | Builds the module that lets the tests in a browser use the services (`crates/probe`), so that nothing in the page's own is there only for them |
| `cargo site prepare` | Does what `engine` does, and gets the compiler, clangd, their headers and their libraries ready in `public/` |
| `cargo site finish` | Adds the service worker, which depends on everything else in `dist/` |
| `cargo site record` | Runs the programs in `parity/` with GCC and writes down what they do ([Parity with GCC](#parity-with-gcc)) |
| `cargo site profile` | Compiles the programs of this repository and writes down which functions of Clang that takes ([Compiling](#compiling)). With four processors, that needs 6 minutes. |

- **Recipes.** Each file has a recipe, and its name ends in a hash of all that goes into it: the compiler's version, the flags, the source. So nothing is made twice, a change makes only the files it affects again, and no browser can take a new file for an old one. A file that no recipe makes any more is deleted. In CI, a build starts from the files of the last one. Every job there makes what is missing, because the first one to finish saves the files for the next build.
- **At the same time.** No recipe waits for another, so there are as many at work as there are processors. From nothing, with four of them, that takes 50 s, and one after another it would take 80 s. The precompiled headers take the longest. Telling V8 to optimize the compiler sooner didn't make them any faster.
- **What scripts have to know**, such as the limits and the names of those files, is in `src/engine/constants.js`, which is written from the constants in Rust. `target/site/headers.json` has the headers from `public/_headers`, for the local servers and the end-to-end tests.
- **JavaScript** is left in two places. Clang is a WebAssembly program, and Node is here anyway because Vite needs it, so `crates/site/src/clang.mjs` runs Clang there, with the same builder and the same `src/workers/builder.js` as the browser. And Vite reads `vite.config.js`.
- **Programs of the system.** `curl`, `tar` and `git` do the downloads. They are on every system that builds Skeletal, and a Rust crate that downloads over HTTPS (`ureq`) would bring 37 others along.
- **`wasm-bindgen`** has two parts, one in the module and one that writes the script, and both have to be of the same version. So the second is a library of `crates/site` too, and not a program that everyone has to install. `Cargo.toml` holds both to one version.
- **`wasm-opt`** isn't used. It would make the download of the engine 1% smaller.

## Why these languages

Rust is the default. C++ is for what is linked into the visitor's program, and JavaScript for what only a script can do in the browser or in a library.

- **Rust** has the page, what reads bytes or text that anyone may have written, builds or runs a program, or decides a verdict, and what builds the site. It is fast at that: the stack check takes 3 ms on a typical program and took 45 in TypeScript, and comparing two million lines takes 0.07 s and took 0.4. Its types and its tools also find mistakes that hide well. The move turned up two in the pipes: a reader could be told that the output had ended and miss a line written just before, and a writer could wait forever for a reader that had just left.
- **C++** has what becomes a part of the visitor's own program, in `cpp/`. The linker puts `fast-io.cpp` and `exceptions.cpp` in place of functions of libc++, so they take and return libc++'s own types.
- **JavaScript** has what only a script can do. A browser starts a worker or a service worker from nothing else. `src/workers/system.js` starts a program and copies between its memory and the module's, `src/workers/runner.js` asks for new stacks, `src/workers/assets.js` downloads and keeps files, `src/page/workers.js` starts workers, and one step of the build runs Clang. Monaco and xterm.js are made for scripts, so `src/page/editors.js` and `terminal.js` set them up, and offer Rust the few calls that it needs. `src/docs.js` only changes a few elements that are already there, which WebAssembly would have to do through JavaScript anyway. Vitest and Playwright load the tests that need a browser, so those are scripts too.

One language for the whole engine means one module, one set of types and one toolchain. So before another one comes in, it has to do something on the code that is here that these can't, and the difference has to be measured. These would also have fitted some of it:

| Language | Its strength here | Why not |
| --- | --- | --- |
| Zig | Small modules, and code that runs while compiling | The compiler doesn't check who owns memory, or what two threads share. It is also [before 1.0](https://ziglang.org/download/0.16.0/release-notes.html), and new versions break code. |
| OCaml | Lexers and parsers | [wasm_of_ocaml](https://ocaml.org/backstage/2026-04-16-wasm-of-ocaml-what-changed-since-6-1) keeps its values in the browser's garbage-collected heap, but nearly everything here is bytes in ordinary memory. Safari has had what it needs only since version 18.2. |
| Haskell | The strictest types | GHC's WebAssembly backend is still a [preview](https://haskell.org/ghc/docs/latest/html/users_guide/wasm.html) with an installer of its own, and each module brings a runtime along. |
| Ada, SPARK | Proofs that code keeps its contracts | WebAssembly needs GNAT-LLVM, and a full runtime library for it is still [an open task](https://forum.ada-lang.io/t/creation-of-a-gnat-ada-runtime-for-wasm/4523). |
| TypeScript | Types for the scripts that are left | Nearly all it still checked was how the end-to-end tests call Playwright, and a wrong call there fails its test anyway. What scripts give to Rust is checked in Rust, and oxlint finds names and imports that don't exist. |
| F# | Types for the judge and the parsers | It brings the .NET runtime along, which is several times the size of this whole engine. |
| TLA+ | Checks that two sides can't get in each other's way, in whatever order they run | It would describe the pipes a second time, and the two can drift apart. `loom` tries the orders on the Rust code itself. A program that had just asked its question could be called idle, and `loom` found the order that does it in under a second. |

## Opening the page

`index.html` is a finished page, just like `docs.html`. `cargo site` writes both, and `crates/interface/src/page.rs` draws the first view with the code that the page's module runs too. So the browser shows the page as soon as it has the HTML. Until the module is there, that view is `inert`, so nobody can click or type in it. Then `src/main.js` clears it away, and the module draws the same again, now with everything that a click does.

The editor comes last. Monaco is 3.5 MB of script, more than four times as much as the rest of the page. So `src/page/editors.js` holds Monaco and everything that uses it, and the module adds the editor once that has arrived.

| | The page shows | It can be used | The editor is there |
| --- | --- | --- | --- |
| In Chrome | 0.06 s | 0.07 s | 0.34 s |
| On a slow phone, with a quarter of the speed and 10 Mbit/s | 0.19 s | 0.50 s | 2.1 s |

With everything in one file, nothing showed before 0.40 s, and on the phone before 2.1 s.

- **Nothing changes** when the module takes over, and `e2e/start.spec.js` compares pictures from before and after. `cargo site` can't know the visitor's computer, though. So a tip names the keys of a Mac only after that, and in a window lower than 471 pixels the bottom panel gets its right height only then.
- **Drawn twice.** The module could also take over the elements that are there. That would need more code, and save 3 ms.
- **The styles** are in the HTML too, or the view would have to wait for one more answer from the server. Vite puts them there, because `page.html` in `crates/interface` imports them in a `<style>`. In development, a change in them therefore reloads the page.
- **The icons.** Monaco brings a font with 650 of them, and the page uses 24. `crates/site/src/icons.rs` makes a font with only those, which is 3 KB to download instead of 68. It keeps the numbers of all shapes, so nothing changes but the shapes themselves (`glyf`), where each ends (`loca`), which letter has which (`cmap`), and their names, which no browser needs (`post`). The browser asks for it as soon as it has the HTML, so the whole font took its share of the line from the module. On the slow phone, that made everything after it 0.05 s later.
- **One after the other.** The editor is asked for only when the module has arrived. Asked for together, they share the line: on the slow phone, the page could be used 0.16 s later, and the editor came 0.09 s sooner.
- **Until the editor is there**, everything else works: cases, files, settings, and running with Ctrl+Enter. The editor takes the focus only if nothing else has it.
- **What can wait** does so until the editor is there: building ahead, and keeping the site's files for offline use.
- **An editor that doesn't arrive** counts as an error, so the screen for those offers the work for download.

## Nothing is saved

The code, the cases and the settings live in memory and end with the page. So nothing stays behind on a shared computer, and each tab holds its own problem.

- **Old saves.** `src/page/old-saves.js` empties `localStorage` and deletes every IndexedDB database, because versions before 24 December 2026 saved there. Remove it once visitors from then have had time to come back.
- **Leaving.** The browser asks before the page closes or reloads if it has work in it, or a problem that Undo can still bring back (`would_lose_work` in `crates/interface`). It still asks after an error has taken the page down.
- **Errors.** After a panic, or an error from the browser in the middle of a change, nothing in the module's memory can be trusted. So `src/main.js` ends everything that the page has started (`src/page/life.js`), clears that memory, and starts the module again with a screen that offers the code for download.
  - The problem, the one before it and the settings survive, because the page hands them to its script after every change (`kept.rs` in `crates/interface`). Those are references to the texts, so it makes no difference how long they are.
  - **Try again** goes back to the page without the results, the tabs and the layout (`try_again` in `crates/interface/src/app.rs`), because the cause may be in one of them.
  - Errors in workers don't take the page down, so they don't come here.
- **Idle tabs.** Chrome unloads idle tabs to free memory, and doesn't ask. It spares a tab once someone has typed into a text box, but it doesn't count `EditContext`, which Monaco uses by default. `src/page/editors.js` turns that off, so typing in the editor counts. Code that was only pasted still doesn't. `chrome://discards` shows what protects a tab.

## Working offline

After one visit the site opens without a connection. Two caches in the browser's Cache Storage make that work, and both hold only files of the site (`crates/conventions` checks who may touch them).

- **The site's own files.** `cargo site finish` makes `sw.js` at the end of the build, from `src/workers/offline.sw.js` and the list of files. This service worker keeps one complete set of them for each version.
  - Pages come from the network first. The kept copy opens only if the network fails, answers with a server error, or takes over 3 s. So a new version shows at once, and a mistake in the worker can't pin anyone to an old one.
  - The other files have a hash in their name, so they come from the cache. So **Run** still works in a tab that was open during a deploy, although the server may no longer have the workers it loads.
  - A new set is thrown away if a page in it needs a file that isn't on the list, which happens while a deploy is spreading. The browser tries again on the next visit.
  - The old set goes when no tab uses it any more.
- **The compiler and clangd.** `workers/assets.js` keeps each file unpacked when it is first used. If a kept file can't be read or compiled, it is downloaded again. If there is no room, everything works as before, from the network.
  - Chrome keeps what it compiled beside the file that it came from. That works for a file in its own cache, and for one in Cache Storage that the service worker answers with. So for Clang's main part, the service worker asks Chrome's own cache first, and takes the kept copy if the file isn't there any more (`openTool`). Then one visit compiles Clang again.
  - While Chrome's or Safari's own cache has the main part, nobody reads the kept copy. If that was damaged, it would only show without a connection, when nothing can replace it. So after the first build of a visit, the worker compares how long the kept parts of Clang are with what was written down when they were kept (`keepUnlessWhole`). Chrome knows that without reading the file, in less than 1 ms.
  - For the main part, that length is in the headers of the request that it is kept under, because the answer has to stay as it arrived. Chrome keeps nothing compiled beside an answer that a script has made, and without its own copy it would compile Clang on every visit: a program is there after 1 s then, instead of 0.5 s.
- **Right after a deploy.** A new page can reach a visitor a moment before all of its files do. So if one of the WebAssembly modules, a file of the compiler, or the script of the worker that builds or runs is missing, the page asks for it five more times within about 15 s (`src/shared/once-there.js`). Without a connection it doesn't wait. If a worker's script is missing, the browser only reports an error without a message, so the worker is started again.
- **No navigation preload.** With it, Firefox shows its own error page when there is no connection, although the worker has an answer.

[Deploying](deploying.md#switching-offline-use-off) says how to switch all of this off.

## Problem files and Undo

Ctrl+Shift+S writes plain JSON, `<name>.skeletal.json`, and Ctrl+O reads it (`crates/problem/src/saved.rs`). Neither has a button, except on the recovery screen.

- **Reading.** A file can be damaged, edited by hand or made to cause harm, so each field is checked and held to the same limits as typing. Whatever doesn't fit is left out, and the page says so. Opening a file never runs it.
- **Versions.** The file has a `version`. Raise it only for a change that older code would misread, because older code then refuses the file. A new field needs no new version: older code ignores it.
- **Size.** Chrome's strings end at 512 MB, so a file larger than 256 MB (`problem_file_bytes`) isn't written, since it might not open again. The file is written in parts, never as one string.
- **Undo.** New problem and opening a file keep what they replace in memory (`previous` in `crates/interface/src/work.rs`), so they don't ask first. There is one step of it. An empty problem doesn't take its place, so pressing New problem twice loses nothing, and neither does a file opened by mistake and left unchanged.

## Importing a problem

Codeforces lets no other site read its pages, so the page has to be brought by the visitor.

- **The bookmark** (`readPage` in `src/page/bookmark.js`) runs on Codeforces, as the text of a function, so it can use nothing outside of it. A bookmark can't be updated once someone has it, so it only collects: the statement's text and the samples. Bookmarks from before 25 December 2026 also send the address, which is ignored. It opens `/#import=…`, and `crates/statement` reads that.
- **Reading.** `crates/statement` finds the name, the limits, the samples and the way to compare in the text, in English or Russian. A pasted page goes through the same function. `crates/problem/src/imported.rs` then makes a problem of it that keeps to the limits.
- **Samples.** A sample can have a line of its own that says `Input` or `Note`, which ends it early in the text. So the bookmark also sends each sample by itself.

## Large test cases

Chrome lays out every line of a text box. A case of 195,000 lines took 900 MB and 2 s to show, and one of 2 million lines crashed the tab. So a text over 2,000 lines or 64 KB (`box_lines` and `box_chars` in `crates/common/src/limits.rs`) shows its first lines instead, and opens in Monaco, which draws only the lines in view.

- **Pasting.** The browser lays a paste out before it sends `input`, so `crates/interface/src/views/case_text.rs` catches a large one in `beforeinput`.
- **Typing.** A box that grows past the limit while someone types in it stays until it loses focus.
- **Tabs.** A case's tab is named `case/<id>/input` or `case/<id>/expected`, which no file can be called (`Tab` in `crates/problem`). `text` and `set_text` of a `Problem` read and write whatever a tab shows.
- **Long lines.** Monaco stops drawing a line after 10,000 characters, so a tab with a longer line wraps.
- **Full texts.** Text past a limit is cut as it's written, and `hear_typing` in `crates/interface/src/editing.rs` cuts the same part from the editor. Putting the whole text in again took 4.8 s for each key typed at the top of a full case, and the cursor jumped to the end.
- **Newlines.** Monaco ends lines with `\r\n` on Windows, which a program would read, so `tidy` in `src/page/editors.js` sets `\n`.

## Compiling

- **Toolchain.** The compiler is `@yowasp/clang`: Clang and LLD built as one WebAssembly program of 74 MB. The build splits it into three parts. It packs all files of the compiler except for the first part, and the browser unpacks them. The packed ones end in `.bin`, because some servers add a header of their own to files they know as compressed.
- **Three parts of Clang.** Cloudflare Pages takes at most 25 MiB per file, so Clang used to come packed. But Chrome keeps a module compiled between visits only if it arrives as plain WebAssembly, so every visit compiled Clang again. Now `split` in `crates/rewrite` makes three modules of it: the functions that programs use (25 MB, or 8 MB to download), Clang's data (2 MB to download), and the functions that hardly any program uses (7 MB to download). Together they make the same programs, byte for byte.
  - On later visits, a program that is run at once is there after 0.5 s instead of 0.9, and takes 0.7 to 0.9 s less of the processor. For those who take their time, the page has the compiler ready by then, so a small program gains less. A longer one is there after 1.1 s instead of 1.8.
  - A first visit waits for 10 MB of Clang instead of 16. Over a line with 20 Mbit/s, its first program is there after 12.6 s instead of 16.1, and without the download after 1.3 s instead of 1.6.
  - **What programs use** is in `profile/clang.json`. To record it, `cargo site profile` gives each function of Clang a mark that it sets when it runs (`mark` in `crates/rewrite`). Then it compiles the programs in `parity/`, `bench/`, `cpp/examples/` and `profile/programs/`, complete and half typed, with and without mistakes. They use 33,481 of the 134,405 functions, or 20 MB of 65. Our programs have no comments, and Clang needs functions of its own for them, so the recorder puts some in front of each.
  - **Room to spare.** The smallest gaps between used functions are filled up, to 26 MB of functions in all. That is nearly as much as Cloudflare takes. A function beside a used one is more likely to be used too. With the functions that used ones call, or with the smallest ones, more programs missed some. A megabyte more means a quarter of that to download, once. A missing function costs 0.3 to 1 s on each visit.
  - **The main part** has a stand-in for each function of the rest that it calls. The first of them that runs attaches the rest, as a second instance with the same memory and tables. So nothing in Clang has to know that it comes in parts.
  - **The rest** is downloaded once the first program is done, and kept for when there is no connection. It is compiled only when a program needs it, and the build then starts again. Compiling it ahead took up to 0.9 s of the processor on each visit, and the next builds were slower meanwhile. Of 200 programs from public collections that the profile hadn't been made for, 2 needed it. Such a program is there after 2.3 s instead of 2.2 on a first visit, and after 1 s instead of 1.4 on later ones.
  - **Chrome's copies.** Chrome writes a new copy each time it has optimized more of Clang, and drops old ones only when its cache of compiled code is full. One copy has 2 to 27 MB. Over nine visits with a longer program, all of them together had 285 MB at most. Writing them takes time too: on a first visit, a longer program that is run after 3 s is there 0.2 s later than before.
- **The builder.** The package also has 250 KB of JavaScript that gives Clang its files and a system to run on, and Skeletal used that at first. Now `crates/builder` does it, on the system that the visitor's programs run on (`crates/system`), so there is only one to look after. The programs come out the same, byte for byte, except for the names of our own folders in the notes about lines. On a first visit the program is there after 2.6 s instead of 3.2, or 3.3 instead of 4.4 if each answer of the server takes 0.2 s longer. After a change it takes 0.28 s instead of 0.33, and the page holds about 150 MB less.
  - `crates/toolchain` has the flags, and decides which files a build needs, which step comes next, and what it means when one fails. The build of the site makes the precompiled headers and `fast-io.o` with it too, so a header always fits the programs that use it.
  - A build runs two programs, the compiler and the linker. A third, Clang's driver, only turns flags into the commands of those two, and its answer never changes. So `cargo site prepare` asks it, and browsers get the answers in `commands.json`. Asking it there took 70 to 95 ms the first time.
  - Clang's own files are one bundle: a list of names and lengths, and then the contents (`bundle.rs`). It has only what a contest program can use, which is 1.8 MB to download instead of 2.7.
  - The visitor's files are in the folder that Clang works in, and ours are below `usr/`. The names of files have no `/`, so none of them can take the place of ours. A file called `usr` is left out.
- **zstd.** `crates/site/src/pack.rs` packs with zstd, which makes the packed files of a first run 27 MB instead of the 37 MB of gzip. Browsers can't unpack it by themselves, so `workers/zstd.js` runs zstd's own decoder as WebAssembly (58 KB, from the `zstddec` package). A decoder in plain JavaScript took 2.8 s for those files, and this one takes 0.5 s, like the browser's gzip. The one in Rust, `ruzstd`, needs almost three times as long.
  - CI packs at level 19, which adds about 40 s to a build from nothing, and keeps the result for the next run. Your machine uses level 9, which takes seconds and makes the files about 13% larger. For the largest files, level 22 would save less than another 0.1%, and a window of 128 MB instead of 8 less than 1%.
  - A file that can't be unpacked is downloaded once more, past the browser's own cache. Some browsers still have gzip files there from before 25 December 2026, under the same addresses.
- **Precompiled header.** Reading the standard headers took most of each compile, so the build precompiles `cpp/stdc++.h` for C++20 and C++23. Code that starts with `#include <bits/stdc++.h>` uses it, and is built in 0.35 s instead of 6.4. Comments may come first, and so may the pragmas that Clang ignores (`Start` in `crates/source/src/facts.rs`). If Clang turns the header down, the code is compiled from source.
  - The header is the largest download of a first visit, and comes last. Once everything else is there, the worker looks each second at how much of it has arrived, and waits only while it will be there sooner than a build without it would be done (`arrivesWithin` in `workers/assets.js`). It used to wait 3 s at most, whatever the connection.
- **Libraries.** The compiler package's own libc++ is built to be small, and `std::sort` on 3 million numbers took 600 ms with it. The same version from wasi-sdk 32 is built to be fast and takes 130 ms, in Firefox too. Printing 2 million lines went from 117 to 60 ms, and a recursive function from 177 to 99 ms in Chrome, which puts more of its calls inside each other now. `crates/site/src/libraries.rs` downloads it, checks the SHA-256 and leaves out the debug information, which makes it 0.3 MB. The package's own libc++ isn't delivered at all. Its C library stays: `scanf`, `printf`, `malloc` and `qsort` were as fast as in wasi-sdk.
- **Exceptions.** Code that uses `try`, `catch` or `throw` is built with them (`crates/source` looks past comments and strings). Other code is built without, so it still runs in browsers from before mid-2025, which lack the instructions for exceptions.
  - They need libraries of their own: libc++, libc++abi and libunwind from wasi-sdk 34, 0.4 MB to download.
  - No wasi-sdk has libraries that are both for exceptions and as old as the compiler's headers, 22.1 against 23.1. Strings, streams, locales and exceptions have the same layout in both. `vector`, `deque` and `mt19937` don't, but no function in the library takes one. Compare them again when either version changes.
  - The precompiled header has to fit too, so there is a second one for each standard, of 14 to 16 MB. It is only downloaded once some code needs it.
  - Clang still makes an older kind of these instructions unless told otherwise. `WITH_EXCEPTIONS` in `crates/toolchain/src/flags.rs` asks for the ones in the WebAssembly standard.
- **Early start.** Loading the compiler takes 0.3 s in Chrome once it is compiled, and longer before that. If the browser already has its files, the page builds the open code in the background once its editor is there and the tab in view (`early_start.rs` in `crates/services`), so the first **Run** is as fast as later ones. It looks for them in the cache first, so it never downloads anything on a first visit.
- **ThinLTO.** Without link-time optimization, a zero-filled 38 MiB global array took 37 s to build. Full LTO fixed that but cut the deepest recursion by a quarter, so builds use `-flto=thin`.
- **Included files.** `Code` in `crates/source` follows `#include "…"` lines, and only the files it finds go to the compiler, so changing a test input doesn't cause a new build. The checks, clangd and Compiler Explorer get the same.
- **`pb_ds`.** Only GCC has it, so `crates/site/src/pb_ds.rs` takes it from the sources of GCC 14.2, at one fixed commit. `cpp/pb_ds/` stands in for the parts of GCC's library that it needs. Code that includes it gets both in a folder of their own (`-isystem /usr/gcc`), which adds about half a second to a build. In a program with exceptions it throws its own, such as `join_error`. The headers are under GPL 3 with the GCC Runtime Library Exception, and both texts are delivered with them.
- **One queue.** Builds and the checks made as you type share a worker (`compiler.rs` in `crates/services`). A build skips the checks queued before it. If a check is running, the build waits when the precompiled header applies, which takes at most about 0.2 s. Otherwise it stops the worker, since a new one has the program after 0.4 s and the check could take 6 s. The compiled parts of Clang are handed to the next worker. A check that still waits for its files goes on, because the build needs them too.
- **Time limit.** A build is stopped after 60 s. That counts only while the compiler runs, so a slow download can't use it up.

## Running

- **Workers.** A program runs in a worker, and `runs/pool.rs` in `crates/services` ends that worker at the time limit, so an endless loop can't freeze the page. All the work around a program happens in the worker too: changing it before it runs, comparing its output, and finding the line of a crash.
  - Starting a worker takes 8 ms, which is longer than most small cases run. So one waits while no program runs, and it takes the next program too when it is done. Every program gets a new memory and a new system, so nothing of the last one is left for it. Twenty small cases took 247 ms with a worker for each, and now take 54.
  - V8 gives back the memory of a program only when it looks for garbage, but that of a worker as soon as it ends. So a worker is ended once its programs have run for 20 ms, after a crash, and after a second without a new one. When twenty cases touched 40 MB each, workers that stayed held 280 MB, and these hold 83.
- **Copies.** No program runs the way the compiler made it. The first worker that gets it makes a changed copy (`copy` in `crates/rewrite`) and compiles that, and the page keeps the result for the next cases. There is one copy for most runs, one for deep recursion, and one that says where it is. The next points explain them.
- **Warm-up.** V8 starts WebAssembly on a quick baseline compiler and never swaps optimized code into a call that is already running. Loops written in `main` would therefore run unoptimized to the end: Floyd–Warshall took 155 ms, against 72 ms with the loops in a helper and 61 ms native. So a case that takes longer than those before it runs twice (`once_warm` in `runs/pool.rs`): first for at most 100 ms, and then again after 150 ms for the optimizer, with the same module. The same loops in `main` now take 65 ms.
  - Longer means at least 10 ms, and twice as long as any case before. Once a case has run for 100 ms, the program counts as warm. So small samples don't wait for anything, and the last eight programs stay warm for the next run.
  - At first only the first case ran beforehand. If that was a small sample, it warmed nothing up. The next case took up to 2.9 times as long, and a second run was fast again, so a right solution could get Time limit exceeded and then pass unchanged.
  - 100 ms are enough. In 20 programs, the first full run took at most 12% longer than the third, also where the heavy part starts late. That was with two processors, although Chrome lets the stopped run compute for up to 2 more seconds.
- **Fast `cin` and `cout`.** libc++ reads and prints numbers 10 to 70 times slower in WebAssembly than native. `cpp/fast-io.cpp` replaces `>>` and `<<` for numbers, and the linker swaps them in with `--wrap`. Reading 700,000 integers went from 2.6 s to 35 ms. Anything unusual, such as hex or a width, still goes to libc++, and `workers/fast-io.compile.test.js` checks that the results are the same. A `double` is read the way GCC reads it, because libc++ also takes the letters of hex numbers, so it fails on `1.5apples`, where GCC reads 1.5.
- **Stack overflow.** The stack grows down towards address 0. An overflow wrapped around to the top of memory and crashed the whole tab, so `crates/rewrite/src/protect.rs` changes each program to check the stack pointer whenever it moves. The stack ends 128 bytes early, because a function that calls nothing may use that much below the pointer without moving it.
- **Null pointers.** On Windows and Linux nothing is at the first 64 KB of addresses, so a null pointer crashes a program. In WebAssembly it is ordinary memory, so a solution could write through one and still be accepted. `crates/rewrite/src/null_page.rs` takes those 64 KB away.
  - Every address that the program uses gets 65,536 subtracted from it. An address below that wraps around to the end of the 4 GB that WebAssembly can address. No program has memory there, so the check that the browser makes anyway stops it. Every other address works as before, and system calls subtract the same (`Guest` in `crates/system`).
  - That is free where the compiler adds a number to the address anyway: for a global array, or in `a[i - 1]`, the two become one. The programs in `bench/` take 3 to 4% longer, in Chrome as in the engines of Firefox and Safari. The worst are loops that do little but read and write memory, with 12%.
  - Folding the subtraction into more of the arithmetic, which needs a model of the program's operand stack, wasn't any faster.
  - Clang has a check of its own, `-fsanitize=null`, which takes only 1% longer. But it goes by the rules of C++, not by what a machine does. It stops `&v[0]` of an empty vector, which does no harm on Codeforces, and it misses a null pointer that goes into `strlen`.
  - A program with vector instructions, which Clang only writes on request, keeps the stack check and goes without this.
- **Deep recursion.** A browser's stack ends after 7,000 to 30,000 simple calls. When a program gets there, the judge starts the case over with a changed copy of it (`crates/rewrite/src/deep.rs`). In the copy, a call between functions that can recurse first adds up how much of the stack they use, and past 500,000 bytes it goes on in a new stack. A DFS along a path of a million nodes takes about 0.2 s.
  - The new stacks come from JSPI (`WebAssembly.promising`), which Chrome has had since version 137, Firefox since 153 and Safari since 27. Older browsers stop at their own limit.
  - Only a program that needs the copy gets it, since the counting makes a function that does little else up to 1.7 times slower.
  - 1,024 stacks are the limit (`MOST_STACKS`). Endless recursion gets there in about half a second.
  - Back from a new stack, the old one may fill by 20% more. Otherwise a node with a million children, right where a stack ends, would switch stacks a million times.
  - V8 looks for garbage when a program gets its memory, and once more when that first grows. In the middle of a deep recursion it has to look at each call on every stack, which takes 35 ms for 500,000 calls. So this copy grows by one page before the program starts, and the worker waits a moment (`grow_early` in `crates/sandbox/src/run.rs`). That brings both forward. A recursion of a million calls took 98 ms before, and now takes 46. The page comes on top of the memory limit and isn't counted as used.
- **The line of a crash.** When a program traps, the browser's stack trace says where: Chrome and Firefox name the exact byte of the program, and Safari only the function. `crates/locate` turns that into lines of the visitor's own files.
  - The compiler notes for each instruction which line it came from (`-gline-tables-only`). That makes a build 5% longer, and the program itself comes out the same, byte for byte. Mind the order of the two flags: with `-gdwarf-4` last, Clang writes ten times as much.
  - The browser ran a changed program, with other addresses, the stack check, and maybe as the copy for deep recursion. So `trace_back` in `crates/rewrite` makes the same changes again and follows the places back. Nothing has to be kept for that, and a program that doesn't crash pays nothing.
  - A crash inside `std::sort` happened in the library, but some line of the visitor's called it. That line is found even if the compiler put `sort` right into it. At most four lines are shown, from the crash outwards.
  - The runner is WebAssembly too, and it stops a program that prints too much from inside a system call. Chrome and Firefox name the runner's file next to its calls, so `locate` can leave them out. Safari doesn't, so there that verdict comes without a line.
  - The compiler's notes are in a format called DWARF, and `locate` reads the part of it that it needs. The usual library for it, `gimli`, would make the runner 114 KB larger, and this makes it 22 KB larger. `gimli` writes the notes that the tests read. LLVM's own `llvm-symbolizer` never disagreed about the 58 programs in `parity/` and `bench/` that compile, at any byte of their code and the library's. Where it knows no line for an instruction of ours, `locate` takes the line before it.
  - An exception that nothing catches has no line, because its calls are gone by the time that is known.
- **The lines that take the time.** After the first case that is too slow, the judge runs a copy of the program that says where it is (`crates/rewrite/src/sample.rs`). It runs for twice the time limit, but at most 3 s. The verdict is already there by then.
  - JavaScript can't look into a running program, so the copy has to ask to be looked at. Each stretch of code without a branch takes its cost off a counter. When the counter is used up, the copy calls the runner, which notes the stack trace and the time since the last one, and sets the counter for about another 0.25 ms (`crates/locate/src/sampler.rs`). The added calls go through a table of their own, so no function changes its number.
  - The time of a stretch is shared between its lines by what their instructions cost. A division counts 25 times as much as an addition, and 10 times when it is by a constant. With decimal numbers it counts 16 times as much, and anything else 3 times. `memset` is a single instruction, so it pays by its size. It is the slowest line of many solutions with many tests, and at first the loop after it was blamed. Time in the library goes to the line that called it.
  - Shares found this way are only estimates. Between long phases of a program the clock decides, but the copy slows code with many branches down more than the rest: 45% of a program's time in `sort` became 61%. Between the lines of one loop only the costs decide, and no list of costs can be right. A processor works on several instructions at once, unless each has to wait for the one before, and memory that isn't in its cache takes many times longer.
  - So the page gives no percentages. It names every line that got at least a fifth of the time of the top one, in at most four ranges, and says nothing if they don't make up half of the time (`crates/locate/src/spans.rs`). In 48 small loops with two lines each, leaving lines out showed which one really takes longest, and 47 times it was named. The last time, the compiler had noted its work under the line of the loop. Percentages were off by 23 points on average, and in 9 of 36 loops the wrong line came first.
  - The programs in `bench/` take 1.7 times as long as such a copy. One sample takes about 15 µs, which isn't counted. Keeping the counter in a local variable, which every function hands on when it calls another, made no difference.
  - For a program that was stopped, only the second half counts, since what comes first isn't what keeps it from ending.
- **Exceptions.**
  - `exit()`, too much output and too deep a recursion stop a program from outside. A JavaScript error would do that, but WebAssembly runs the program's destructors for one on its way out, and GCC's programs don't. So the runner notes the reason and runs into an `unreachable` instruction of its own, which nothing in the program can catch.
  - If nothing catches an exception, GCC's programs stop at the `throw`. WebAssembly only looks for a `catch` while it leaves each call, so the destructors have run by the time it finds none. `cpp/exceptions.cpp` then prints what GCC's programs print, and the verdict names the exception.
  - An exception skips the end of each call it leaves, where the copy for deep recursion takes that call off its count. So in that copy a function with a `catch` notes the count when it starts and puts it back when it catches something. Otherwise its stack would seem emptier than it is, and a deeper recursion would overflow it.
  - One `throw` takes about 0.3 µs in Chrome and 15 µs in Firefox. Firefox also gets slower with depth: an exception that passes 5,000 calls with something to destroy takes about a second there.
- **Buffering.** Standard output looks like a file to the program, so the C library buffers it as it would under a judge.

## Checkers and testlib.h

After each case, `checker.cpp` runs as a program of its own on `input.txt`, `output.txt` and `answer.txt`, and `crates/judge` reads its exit code as `testlib.h` means it. An interactor gets the same files and arguments, and can write `output.txt`, which `registerInteraction` insists on. The checker gets 1 GB of memory and 30 s, whatever the problem's limits are, because it isn't the program being judged.

`crates/site/src/testlib.rs` downloads `testlib.h` from one fixed commit when the site is built, checks its SHA-256 and changes four places in it: two `try` blocks and one `throw`, so that checkers can be built without exceptions, and `PC_BASE_EXIT_CODE`, so that part of the points can't look like another result. If a new version has nothing to change there, the build fails. The compiler gets the file only when code includes it, and a file named `testlib.h` in the problem comes first.

`testlib.h` is slow to compile: a checker took 17 s without a precompiled header, and 10 s with one. Code that starts with `testlib.h` uses the precompiled `<bits/stdc++.h>`, which has all the headers it includes. It also skips Clang's own optimization passes (`NOT_OPTIMIZED` in `crates/toolchain`), because the linker runs them again on the parts that are used. That takes 6 s, and the program is kept for later runs.

`cpp/examples/` has the `checker.cpp` and `interactor.cpp` that Settings makes. The documentation page shows the same ones.

## Interactive problems

`main.cpp` and the interactor run at the same time, joined by two 64 KB ring buffers in shared memory (`crates/pipe`). A program that reads from an empty pipe or writes to a full one sleeps in `Atomics.wait`. Every 100 ms the page checks whether both are asleep. If two checks in a row find that, and nothing has moved in between, the case gets Idleness limit exceeded. One check isn't enough: it reads one pipe after the other, and a program may ask its question in between. Then the interactor still seems to wait, although it has something to read.

If one side rejects and the other crashes, the first to end decides the verdict. So a worker says that its program has ended before it closes the pipes. The other side can only react after that, so its end always comes second. In the other order, a program that crashed got Wrong answer now and then.

Rust's atomic operations work only on a module's own memory, and this memory belongs to two workers. So each step is one of JavaScript's `Atomics` functions, and `crates/pipe` decides which comes when. The tests give it other memories: one that two real threads share, and one from [loom](https://github.com/tokio-rs/loom), which runs a test once for every order in which threads can take their steps, with up to three interruptions, or two when the page watches as a third.

**The transcript** is a second piece of shared memory (`crates/pipe/src/transcript.rs`), so it can be read after a worker was ended. Each side notes what it prints, with a number from a common counter, before it writes to the pipe, so an answer always has a higher number than its question. The page reads it before it stops an idle pair. Stopping closes the pipes, which wakes both programs, and Chrome lets them print the rest that was never flushed. What a side prints without being interrupted is one message. The last 256 of each side are kept, and the first 1 KB of each. 100,000 round trips take as long as without it, about 1.3 s.

Shared memory needs the cross-origin isolation headers in `public/_headers`. clangd's threads need them too. Safari doesn't start a worker if they are missing from the answer that its file hasn't changed. Cloudflare sends them there, and `headersOnEveryAnswer` in `vite.config.js` makes the local servers do the same.

Some browsers have no shared memory at all, such as the one inside many Android apps. There an interactive problem says that it can't run, and every other program runs as usual (`e2e/no-shared-memory.spec.js`).

## clangd

`@decompme/clangd-wasm-core` is clangd built with Emscripten. Its worker gives it the standard headers that Clang gets, and passes Language Server Protocol messages to `clangd.rs` in `crates/services`, a small client that ignores diagnostics for anything but the latest version of the code. It assumes that a missing header stays missing, so a change in an included file asks for a full rebuild (`forceRebuild`). That takes as long as starting up when `<bits/stdc++.h>` is involved, so edits in a header wait until you stop typing for 1.5 s. While cases run, edits are held back from it, because it competes for the processor: cases that take 115 ms took 250 to 340 ms while clangd was starting.

## Check with GCC

`gcc.rs` in `crates/services` sends one case to Compiler Explorer, to GCC 13.2 for C++20 or 14.2 for C++23 (`on_codeforces` in `crates/explorer`), and compares the output here with the same functions as **Run**. A custom checker also runs here. When Codeforces updates its compilers, change the ids there, correct the month in `docs/manual.md`, and record the programs in `parity/` again.

Compiler Explorer gives a program less than Codeforces does. The limits are in `etc/nsjail/user-execution.cfg` in its repository, so look there again if a verdict seems wrong.

- **Half a processor core**, as 500 ms in every second. A program that needs 1.9 s of a whole core takes about 3.1 s there, and none takes over twice its time (`CORE_SLOWDOWN` in `crates/explorer`). Only past that is the time limit surely exceeded. Up to there, a right answer is accepted, but slow.
- **200 MiB of memory**, less than the 256 MB of many problems. A program that needs more is killed, which is exit code 137 (`KILLED`). That doesn't show that it breaks the problem's own limit, so it gets no verdict.

An answer belongs to the code, the case and the settings it was made with. `is_about` in `crates/interface/src/judging.rs` decides that whenever the problem changes: an answer about something else goes away, and a request on its way is cancelled.

## The terminal

`crates/terminal` is a small shell, and xterm.js draws it. The whole shell is one `async` function (`session.rs`). A command that needs a key or an answer waits for it right there, so there is no table of states, and one queue holds whatever was typed ahead. The page lends it the screen and the files (`Host`, in `crates/interface/src/terminal.rs`).

`g++` and the programs it builds are requests to Compiler Explorer, which `crates/explorer` writes and reads. To use another GCC, change `GCC` there to an id from `https://godbolt.org/api/compilers/c++`. Compiler Explorer calls the source file `<source>`; the terminal puts the real name back in g++'s messages, but leaves what the program prints alone.

## Parity with GCC

`parity/programs/` holds contest programs that use what solutions use, and `parity/gcc.json` holds what they print and how they end with GCC 13.2 for C++20 and 14.2 for C++23, with 256 MB of stack, as on Codeforces. `tests/parity.test.js` runs each one through the judge and compares. A program that can't get GCC's verdict is listed in `parity/programs.json` with the verdict it gets and the reason, and the suite fails when that verdict changes, so the reasons stay true.

To add a program, write it, list it in `programs.json` with its inputs, and record it. With no names, everything is recorded again, in 40 s with four processors:

```bash
GCC13=/path/to/g++-13.2 GCC14=/path/to/g++-14.2 cargo site record NAME
```

Both versions are on conda-forge as `gxx_linux-64`. A test in `crates/site` fails if a program isn't listed, or wasn't recorded with all its inputs and the version in `on_codeforces`. When a difference goes away, take it out of `docs/manual.md` too.

`cpp/stdc++.h` stands in for GCC's `<bits/stdc++.h>`. It includes what GCC's does, except for threads, the file system, and a few headers that libc++ lacks or contests don't need. It turns on the old names that libc++ hides, such as `random_shuffle`, and defines `__gcd` and `__lg`, which are GCC's own and common in contest code. `cpp/bitset-find.h` does the same for `_Find_first` and `_Find_next`: the build adds it to libc++'s `<bitset>`, and stops if that header has changed too much.

## Keyboard and screen readers

`e2e/accessibility.spec.js` opens every part of the page and lets [axe](https://github.com/dequelabs/axe-core) look at it, which has to find nothing. Firefox skips that test, because version 162 crashes when axe looks at Settings. What axe can't see is tested with the keyboard alone.

- **Arrow keys.** `step_focus` in `crates/interface/src/views/parts.rs` moves the focus between the tabs, files or menu items of a list. It doesn't open anything, so Enter does.
- **Dividers.** A `sash` (`views/workbench.rs`) is a separator with a value, which is its panel's size in pixels.
- **Closing a tab.** The × isn't a button, because a tab may not contain one. The Delete key does the same, and then the focus goes to the tab that is open.
- **The editor** keeps the Tab key for indenting until Ctrl+M, a switch that comes with Monaco.

## The documentation page

`docs/manual.md` is the text of `/docs`, and `crates/manual` makes `docs.html` of it. That is a finished page: it can be read before any script has run, and loads neither Monaco nor the compiler.

| In `manual.md` | On the page |
| --- | --- |
| `{max_cases}` | What the code says: a limit, a name, a version, the default g++ command (`values.rs`). An unknown name stops the build. |
| `{verdict WA}` | The name of a verdict, in its color |
| `*Ctrl/⌘ + S*` | Keys. After the `/` comes the key of a Mac, and `/Shift` is needed only there. |
| `{#speed tab=Speed}` | The address of a section, and the name of its tab |
| A block of `cpp`, `command`, `session` or `speed-chart` | Code in the editor's colors, a command to copy, what someone types, the chart |
| `![…](interaction)` and `![…](wrong-answer)` | The diagram, and the case with a wrong answer. `crates/judge` decides what that case says and `crates/interface` draws it, as they do in the app, and `e2e/docs.spec.js` compares it with a real one. |

`src/docs.js` does what needs a script: the keys of a Mac, the Copy buttons, the current tab, and closing the page on the way back to the editor.

The page used to be made of React components, which were mostly text between tags. As a finished page it shows after 64 ms instead of 116, and on a slow phone after 0.6 s instead of 1.1. It takes 21 KB instead of 92. Text that is just text is also easier to change, and GitHub shows it.

Two things on it don't update themselves:

- The times in the chart. After a change that affects speed, run `npm run bench` and copy the new ones into `manual.md`.
- The differences from Codeforces. Check them after updating `@yowasp/clang`.

The tests of `crates/manual` check the links, and that every verdict, g++ flag and benchmark program is there. `e2e/docs.spec.js` runs the example programs in the app.

## The bundle

Two plugins in `vite.config.js` change what comes from Monaco:

- `drop-unused-monaco` leaves out what Skeletal can't use: the other languages, the diff editor, and what waits for a service that nothing here offers, such as renaming, formatting and inline suggestions. That is 90 files and 10 MB, and 0.6 MB of the editor's script. If a new version of Monaco moves one of these parts, it is back in the build, and nothing breaks. Monaco also offers its features one by one (`monaco-editor/features/…`), but in version 0.58.0 the one for suggestions lacks the list that shows them.
- `use-npm-dompurify` replaces Monaco's own copy of DOMPurify 3.4.17, which has two known `SAFE_FOR_TEMPLATES` bypasses, with the version under `overrides` in `package.json`. Remove the plugin and the override once Monaco ships 3.5.0 or later.

Vite's own script for `modulepreload` is left out, because every browser that can run Skeletal knows that already.

## Testing

- `npm run test:rust` takes 15 s once it is built, and most of it is looking for input that breaks a rule. `proptest` makes that up, such as keys for the terminal or system calls with any arguments. Its random numbers come from its simplest generator (`.cargo/config.toml`), because nobody has to be kept from guessing them. That saves 3 s. `crates/rewrite/tests/rewritten/generated.rs` changes random modules from `wasm-smith`, and compares what they do before and after in an interpreter. `null_page.rs` next to it does that for every instruction that reads or writes memory.
- For development, only the crates are optimized in which the tests or the site's tool compute a lot (`profile.dev` in `Cargo.toml`). When almost all of them were, each run of the tests took 2 s less, but from nothing they took 120 s instead of 60 s, and the first start 10 s more. Crates from elsewhere also leave out the checks that are only there for development, such as for overflows. Ours keep them.
- `npm test` takes a few seconds, and uses the real engine. The tests that compile real programs take about a minute, so they are named `*.compile.test.*` and run with `npm run test:compile`. `crates/conventions` checks the names. `npm run test:parity` takes about a minute and a half. Every pull request and every deploy runs all four.
- `npm run lint:rust` runs rustfmt and Clippy. It looks at `door`, `browser`, `page`, `probe`, `runner` and `builder` a second time for WebAssembly, because that code exists only there.
- GitHub runs everything with Node 26. The oldest version that works is the one that Wrangler asks for (`engines` in `package.json`).
- `npm run lint` knows which names a browser, a worker and Node have (`overrides` in `.oxlintrc.json`). So `document` in a worker is an error, and so is an import of something that a script doesn't export.
- The browser tests run one file at a time, so that the timing tests have the processor to themselves.
- An unknown address gets an error 404 from Vite's servers too (`appType` in `vite.config.js`), as on the live site. By default they answer with the page. For the test of a missing script, Vite then got ready all that the page needs, and reloaded the tests while they ran.
- `e2e/site.live.js` checks the deployed site itself, because headers and caching come from Cloudflare and no local test sees them. [Deploying](deploying.md) explains it.
- The end-to-end tests run in Chrome, Firefox and WebKit, the engine inside Safari. For one of them, run `npx playwright test --project=webkit`. Playwright's WebKit says that it runs on a Mac even on Linux, where Monaco would then wait for the Mac's keys, so `playwright.config.js` corrects it.
- The end-to-end tests fill in each problem through the page, as a visitor would (`openProblem` in `e2e/support.js`).
- Playwright catches a file dialog only after a test has asked for one, and a busy page can learn of that later than of the key that opens it. About 1 in 90 dialogs got lost that way, and the test waited until its time was up. So `openStart` asks for them before the page even loads.
- Chrome switches to a new service worker once no tab uses the old one and that one has nothing left to do. The offline test closes all tabs and opens the site again, so it waits half a second in between. At once, 4 of 72 attempts failed.
- Chrome lets a worker compute for up to 2 more seconds after `terminate()`. So after a test that stops an endless loop, the next one has to share the processors with it. That made the test that compares loops in `main` and in a helper fail its first try in 15 of 25 runs on GitHub. Now it waits first. The test keeps the best time for each position out of up to six tries, each with a new program, because the old one is warm by then. A busy computer slows down any of them, but a loop that runs unoptimized is slow every time.
- `e2e/look.spec.js` compares a screenshot only when `VISUAL=1`, because fonts differ between machines. The **visual** job in `ci.yml` uploads the screenshots it records. To start comparing against them, commit the `e2e/look.spec.js-snapshots` folder from that artifact.
- After updating `@yowasp/clang`, run `cargo site profile` and commit `profile/clang.json`. A profile fits only the version of Clang that it was recorded with, and the build stops if you forget. Then run `npm run test:compile`, which fails if its output can't be protected any more, and `npm run test:parity`, which shows what changed for real programs. After updating clangd, run `npm run test:browser` and `npm run test:e2e`, which start the real one.
