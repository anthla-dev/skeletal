# Skeletal

A browser IDE for Codeforces-style problems. Write C++ next to your test cases, press Run, and get a verdict for each case (AC, WA, TLE, MLE, RE, OLE, CE) with run time, memory, and a diff around the first mismatch.

Everything runs in the browser. **Run** compiles C++ with Clang running as WebAssembly, and the terminal compiles and runs with real `g++` on [Compiler Explorer](https://godbolt.org/). Your code and test cases are saved in the browser, so a reload picks up where you left off. The page looks like VS Code 1.150 with its default Dark 2026 theme, and the code editor uses VS Code's Dark+ colours: the same editor font, syntax colours and layout, with the test cases, the compiler output and the terminal in tabs you can drag wherever you like. The site is a set of static files on Cloudflare Pages' free plan, with no server behind it.

Live site: https://skeletal.pages.dev (this branch deploys to Cloudflare Workers instead, at `https://skeletal.<your-subdomain>.workers.dev`; see [Moving from Pages to Workers](#moving-from-pages-to-workers))

## Using it

| Action | Keys |
| --- | --- |
| Run every case (or **Run all cases** in Test cases) | Ctrl/⌘ + Enter |
| Rerun only the cases that didn't pass | Ctrl/⌘ + Shift + Enter |
| Download the code as a `.cpp` file | Ctrl/⌘ + S |
| Open the terminal, or fold away the area it's in | Ctrl + ` |

- **Errors as you type.** Once you change the code, Clang checks it whenever you stop typing for half a second, and underlines errors and warnings in the editor as VS Code does. Hover over an underline for the message. The status bar's counts follow the latest check; Output still shows the last **Run**'s build.
  - The first check downloads the compiler, about 45 MB once, so the first underlines take a few seconds. Opening the site downloads nothing until you change the code or press **Run**.
  - Code that starts with `#include <bits/stdc++.h>` is checked in about 0.15 s. Other includes are read from source each time, which can take up to about 3 s; Skeletal then waits as long as the last check took before starting the next one.
  - Nothing is checked while cases run, so checks don't slow the timed runs. A check that is still going when you press **Run** is finished first if it's quick, or stopped if it's slow.
  - Turn it off in **Settings** under Editor. Underlines then come only from **Run**, as before.
- **Code intelligence (optional).** Turn on **Code intelligence with clangd** in Settings under Editor for completions that know your types (`v.` lists `vector`'s members), the type and documentation of whatever you hover over, parameter hints as you type a call, and F12 to go to a definition in `main.cpp`. clangd's errors and warnings then replace the as-you-type underlines, marked on the exact characters rather than the whole line.
  - It downloads 22 MB the first time, then the browser keeps it. Each time the page opens, clangd spends about 20 s reading `<bits/stdc++.h>` before it starts helping; the status bar shows **clangd** with a spinner until then, and the usual underlines keep working meanwhile. After that, an edit is checked in about 1.5 s.
  - It runs in its own worker and uses a few hundred MB of memory, which is why it is off by default.
  - Starting up keeps the processor busy for about 35 s in all: the 20 s before the spinner goes, then about 15 s more while clangd indexes the headers. Cases run in that time can take up to 3 times as long as usual, so wait a little after the spinner goes before you judge timing. Once started, clangd is idle until you edit, and Skeletal holds your edits back from it while cases run, so it doesn't slow them.
- **Stress testing.** Add `gen.cpp`, which prints a random input, and `brute.cpp`, a slow solution you trust, with the **+** beside the editor tabs. **Stress test** at the top of Test cases then runs `gen.cpp`, `brute.cpp` and `main.cpp` in turn until `main.cpp` disagrees with `brute.cpp` or crashes, up to 1,000 runs or 60 seconds.
  - `gen.cpp` gets the run number as `argv[1]`, so seed with it, as in `mt19937 rng(atoi(argv[1]))`. Its input can be up to 1 MB.
  - The first input that breaks `main.cpp` becomes a new case, with `brute.cpp`'s output as expected, and runs straight away so you see the diff. If `brute.cpp` itself crashes, its input still becomes a case, with no expected output. If Test cases is full, the input goes in a file named `stress-in` instead.
  - Output is compared with the problem's Compare mode. **Stop** ends a stress test.
- **Interactive problems.** Set Compare output to **Interactive, with interactor.cpp** in Settings and add a file named `interactor.cpp`. Each case then runs `main.cpp` and the interactor together: what one prints, the other reads.
  - The interactor reads the case's input from the file `input.txt` and its answer, if you typed one, from `answer.txt`. It exits with 0 to accept, or with 1 or 2 to reject; what it prints to `cerr` is shown with the verdict.
  - As on Codeforces, flush after each line you print (`endl`, `cout.flush()` or `fflush(stdout)`). If both programs end up waiting for each other, the case gets **ILE**, idleness limit exceeded.
- **C++23 or C++20:** pick the standard from the menu just before the problem name, at the top left. New problems start with C++23, and the choice is saved with the problem.
- **Leave Expected output empty** to just run a case. It shows as "Ran without a check", and **Use as expected output** copies the program's output into the case. The button is turned off when the output was longer than 64 KB, because only the first 64 KB is kept.
- **Settings** (top right) holds three kinds of options. Each group has **Reset to defaults**, which is greyed out when nothing in it has changed.
  - For the open problem: the time limit, the memory limit, and how output is compared (tokens with whitespace ignored, tokens ignoring case, numbers with a tolerance, lines ignoring trailing spaces, or exact). These are saved with the problem. Resetting them leaves the code, the cases and the name alone.
  - For the editor: autocomplete suggestions, automatic closing of brackets and quotes, the minimap beside the code, underlining errors as you type, clangd code intelligence, tab size (2 or 4 spaces), font size, and the starting template. **Edit template** opens a window where you can change the code new problems start with, then **Save** it or **Restore default**. These are remembered in this browser. Resetting asks first if you have a custom template.
  - The panels: switches to turn off **Test cases**, **Output** and **Terminal** if you don't use them. The editor and the Explorer always stay. A panel you turn off is gone everywhere: Ctrl/⌘ + Enter doesn't run with Test cases off, a failed compile doesn't open Output when it's off, Ctrl + ` does nothing with Terminal off, and the status bar leaves out what it would show. Turning off Test cases stops a run in progress, and turning off Terminal stops whatever is running in it. A panel you turn back on comes back in its usual place. These switches are remembered in this browser. **Reset to defaults** turns every panel back on and puts the Explorer back on the left, the test cases on the right, and the output and terminal at the bottom; **Reset layout** on a tab's right-click menu moves the panels back but leaves the switches alone.
- **Download .cpp** saves the editor's code as a file named after the problem, or `Untitled-problem.cpp` if it has no name, ready to submit.
- **New problem** clears the code, the cases, the files and the problem's settings. If there is anything to lose, it asks first. It also stops anything running in the terminal, forgets compiled programs, and starts the editor's undo history afresh, so nothing from the old problem can come back.
- **Your work is saved in this browser.** The code, the cases, the problem's name and its settings are saved as you type, and come back when you reload or reopen the site. Run results aren't kept, so run again after a reload.
  - Saved work stays in this browser on this device. Clearing the site's data, or browsing in a private window and closing it, deletes it.
  - Only one tab saves at a time. A second tab shows **Not saved: open in another tab**. **Use this tab** loads what the other tab saved and saves from this tab from then on; the other tab then shows the notice instead.
  - If the browser won't let the site store data, or storage is full, the bar shows **Not saved** next to the problem name. Hover over it for the reason, and download your code before you leave.
- **Files and editor tabs.** Like tourist's `in1` open next to `sol.cpp`, test inputs can sit in tabs beside `main.cpp`.
  - The **+** at the right of the editor's tabs makes a new file named `in1` (then `in2`, …) and opens it, so you can paste a test straight in. The terminal reads it with `./main < in1`.
  - Double-click a tab (or press F2) to rename its file. The **×** closes a tab but keeps the file; middle-click closes too.
  - The **Explorer** (the file icon at the far left) lists `main.cpp` and every file, including ones the terminal wrote, such as `out1`. Click one to open it, or hover to rename or delete it.
  - A file ending in `.cpp` is highlighted as C++ and can be compiled in the terminal, so a brute force in `brute.cpp` works: `g++ brute.cpp -o brute`.
  - Files are saved with the problem, up to 50 of them, 4 MB each and 32 MB in all, and **New problem** clears them. A test case's input and expected output can each hold 8 MB. The open tabs are remembered in this browser.
- **Views and layout.** Besides the editor there are four views, each a tab:
  - **Explorer** lists the files, as above. It starts folded on the far left.
  - **Test cases** has the **Run all cases** button at the top, then the verdict and the cases. Starting a run shows it, as VS Code shows test results when a run starts.
  - **Output** shows what the compiler said during the last **Run**. Click a message to jump to its line. A count on the tab shows how many warnings or errors there are. If the code doesn't compile, Output is shown by itself.
  - **Terminal** is for compiling with `g++` and your own flags and testing on your own input, apart from the cases.
  - **Moving views.** Drag a tab onto another tab to put it there, or within its own row to reorder. Drag it near the left, right or bottom edge of the editor to open it in that side bar or panel. You can also right-click a tab and choose where to move it. The terminal keeps everything on it when it moves.
  - **Folding.** The arrow at the right of each tab row folds that area away: the bottom panel folds down to its tabs, and a side bar folds to a strip of icons. Click an icon to open it again. Dragging an edge resizes an area, and dragging it most of the way closed folds it.
  - Ctrl + ` shows the terminal wherever it is, and pressing it again folds that area. The layout is remembered in this browser.
- **The status bar** at the bottom shows the error and warning counts from the latest check or build, and the last result. With clangd on, it also shows whether clangd is starting, ready or stopped (hover for the reason). Click either to show its view. With Output turned off the counts stay but can't be clicked, and with Test cases turned off the last result isn't shown. On the right are the cursor's line and column, the tab size and the C++ standard.
- **Looks like VS Code.** The page uses VS Code's Dark 2026 colours and the code editor uses VS Code's Dark+ theme, with syntax colours that match what VS Code shows for C++ in Dark+ with the C/C++ extension. The editor uses VS Code's default font for your system (Consolas on Windows, Menlo on macOS, Droid Sans Mono on Linux) at its default size (14 px, or 12 px on macOS) and line height, with the same gutter, breadcrumbs, minimap and sticky scroll. The terminal uses the same font. Sizes and colours were checked against VS Code 1.150 itself, side by side in the same window size: the panels, tabs, status bar and editor line up to the pixel.
- **Terminal.** The terminal compiles and runs with real GCC 16.2 on [Compiler Explorer](https://godbolt.org/), a free public service, so what `g++` prints, warnings and sanitizer reports included, is g++'s own. The editor's code is the file `main.cpp`. Type `help` in the terminal for a summary.
  - `g++ main.cpp -o main -O2 -Wall -Wextra -Wshadow -D_GLIBCXX_DEBUG -fsanitize=address,undefined -g` compiles with your flags, passed to g++ as they are. `c++` works too. While it waits, a dim line says `compiling main.cpp on godbolt.org…`. Like `g++`, a compile that has nothing to report prints nothing: the next `$` means the program is ready. g++'s messages name your file, as they would on your own machine.
  - `./main < in1` runs the program with `in1` as its input, and `./main < in1 > out1` saves what it prints. `./main` alone asks for the input: type or paste it, then press Ctrl+D to send it. The program runs on Compiler Explorer's machine, so it can't wait for input you type while it runs. `time ./main < in1` says how long it ran there.
  - A crash is reported as bash would, such as `Segmentation fault`, and any other non-zero exit code is shown after the output. A program that runs longer than Compiler Explorer allows (20 s) is stopped, and Compiler Explorer says so. Compiler Explorer also keeps only the first 1 MB a program prints, so a program that prints more is stopped there, with a note.
  - The program is what you compiled: editing the code afterwards changes nothing until you run `g++` again.
  - `code in1` opens a file in an editor tab, making it if it doesn't exist. `cat > in1` makes one in the terminal instead: paste or type it, then press Ctrl+D. `echo 5 > in1`, `ls`, `cat FILE` and `rm FILE` work too. Join commands with `&&` or `;`.
  - `g++ brute.cpp -o brute` compiles another `.cpp` file the problem has. Running a name that isn't a program, such as `sol < in1` when you compiled `main`, tells you the name you did compile.
  - Each compile and run needs godbolt.org. If it can't be reached, is busy or turns a request down, the terminal says so. **Run** and the test cases don't need it.
  - Ctrl+V pastes and Ctrl+C copies what you've selected, as in VS Code's terminal; with nothing selected, Ctrl+C stops a compile, a run or the input you're typing. Ctrl+Shift+V and Ctrl+Shift+C work too.

## Security

**Run** and the test cases run in your browser, and their code is never sent anywhere. The terminal is the exception: when you compile or run there, the code, the editor files it `#include`s and the run's input are sent to Compiler Explorer (godbolt.org). Nothing is sent until you do. [SECURITY.md](SECURITY.md) covers how programs are sandboxed, what Compiler Explorer receives, the security headers, the size limits, and the December 2026 audits with what they fixed.

## Deploying to Cloudflare

You need:

- Node.js 20.19 or newer, or 22.12 or newer (`node --version` shows yours)
- A free Cloudflare account

Run each command from the repository folder, one at a time.

1. Install the dependencies:

   ```bash
   npm ci
   ```

2. Run the tests. This is optional and takes under a minute:

   ```bash
   npm test
   ```

3. Sign in to Cloudflare. A browser tab opens where you approve access:

   ```bash
   npx wrangler@4 login
   ```

4. Build and upload the site:

   ```bash
   npm run deploy
   ```

   The site is a Cloudflare Worker that only serves files, named by `name` in `wrangler.toml`. The first deploy creates it. If your account has no `workers.dev` subdomain yet, Wrangler asks you to pick one. Wrangler prints the site's address when the upload finishes: `https://skeletal.<your-subdomain>.workers.dev`.

### Checking a deploy

Open the site and press Run. The first Run downloads about 26 MB of compiler, then 16 MB (C++20) or 18 MB (C++23) of precompiled header. Later visits load both from the browser's cache. To confirm the cache rule is active:

```bash
curl -sI https://skeletal.<your-subdomain>.workers.dev/clang/22.0.0-git20695-13/llvm.core.wasm.bin
```

The response should include `cache-control: public, max-age=31536000, immutable`. The folder name is the version of the `@yowasp/clang` package.

Every page is served cross-origin isolated. To confirm those headers are served:

```bash
curl -sI https://skeletal.<your-subdomain>.workers.dev/ | grep -i cross-origin
```

The response should include `cross-origin-opener-policy: same-origin` and `cross-origin-embedder-policy: require-corp`.

Then open the terminal and run `g++ main.cpp -o main && ./main`, type an input and press Ctrl+D. It should compile and run on godbolt.org. If the terminal says it couldn't reach Compiler Explorer while https://godbolt.org opens in the same browser, check that `connect-src` in `public/_headers` still lists `https://godbolt.org`.

### Deploying automatically from GitHub

Every push to `main` runs `.github/workflows/deploy.yml` on GitHub Actions. It installs the dependencies, runs the linter and the tests, and deploys. If either fails, nothing is deployed. Pushes that change only `README.md` or `LICENSE` don't deploy. To deploy by hand, open the repository's **Actions** tab, choose **Deploy**, then **Run workflow**.

The workflow needs two repository secrets. Set them up once:

1. In the Cloudflare dashboard, open **Account API tokens** and choose **Create Token**, then **Custom Token**. Give it the permission **Account → Workers Scripts → Edit**, create it, and copy the token.

2. Print your account ID:

   ```bash
   npx wrangler@4 whoami
   ```

3. On GitHub, open the repository's **Settings → Secrets and variables → Actions** and add two repository secrets: `CLOUDFLARE_API_TOKEN` with the token, and `CLOUDFLARE_ACCOUNT_ID` with the account ID.

### Checking a pull request

Every pull request runs `.github/workflows/ci.yml`: the linter, the type check, the tests and a build. When the pull request comes from a branch of this repository, it also uploads the build as a new version of the Worker without deploying it, with the address `https://pr-<number>-skeletal.<your-subdomain>.workers.dev`, and puts that address in the run's summary, under **Actions**. The live site isn't touched. Pull requests from forks get the checks but no preview, because GitHub doesn't give forks the Cloudflare secrets.

Both workflows keep `public/clang` in GitHub's cache, so the compiler is compressed and the headers and fast I/O are precompiled only when the compiler, `src/workers/stdc++.h`, `src/workers/fast-io.cpp` or `scripts/prepare-clang.mjs` changes. `public/clangd` is copied fresh on each build, which takes a few seconds.

Dependabot (`.github/dependabot.yml`) opens a pull request each week for newer npm packages and GitHub Actions, so each update goes through the same checks.

### Publishing changes

Push to `main`, and the workflow deploys the change. Running `npm run deploy` on your own machine still works too.

Before pushing, the same checks the workflows run are:

```bash
npm run lint
npm run typecheck
npm test
```

`npm run lint` runs oxlint (`.oxlintrc.json`) with its correctness rules and the React rules that come from the React Compiler, which catch hooks called conditionally, values mutated during render and effects with wrong dependencies.

To check a change online first without touching the live site, upload it as a preview. Build it:

```bash
npm run build
```

Then upload it without deploying it:

```bash
npx wrangler@4 versions upload --preview-alias preview
```

Wrangler prints a separate preview address, `https://preview-skeletal.<your-subdomain>.workers.dev`.

### Moving from Pages to Workers

Cloudflare's newer hosting features, such as Previews for branches, come to Workers rather than Pages, and a Worker can later grow code of its own (for example, fetching Codeforces problems, which a browser page can't do across origins) without moving again. This branch deploys the same files as a Worker with static assets; `public/_headers` works there unchanged, and so does the 25 MiB limit per file.

The address changes from `skeletal.pages.dev` to `skeletal.<your-subdomain>.workers.dev`, and work saved in the browser doesn't follow it, because each address has its own storage. Before switching, download any code you want to keep from the old site. The Pages site keeps serving its last deploy until you delete the project, so it's a fallback but no longer gets updates. To use your own domain, add it to the Worker under **Settings → Domains & Routes**. The GitHub token needs the Workers permission above instead of the Pages one.

While editing code, `npm run dev` serves the app at http://localhost:5173 and reloads it on every save.

### Updating the compiler

```bash
npm update @yowasp/clang
```

Then run `npm test` before deploying. The stack-check tests compile real programs with the new compiler and fail if its output can no longer be instrumented.

clangd comes from `@decompme/clangd-wasm-core`, pinned to an exact version. After updating it, run `npm run test:browser` and the end-to-end tests, which start the real clangd.

## How verdicts are decided

Before any case runs, a compile error gives **CE** for every case, with errors and warnings marked in the editor. Global and static data larger than the memory limit gives **MLE** for every case.

Each case is then checked in this order:

1. **TLE:** the run took longer than the time limit × 3. A run is stopped at that limit plus 0.5 s.
2. **OLE:** the program printed more than 64 MB.
3. **MLE:** memory went over the limit, or an allocation failed (`std::bad_alloc`, or an abort within 5% of the limit).
4. **RE:** the program crashed. The reason names the cause: out-of-bounds access (SIGSEGV), division by zero (SIGFPE), abort or failed assert (SIGABRT), stack overflow, recursion too deep for the browser, or a non-zero exit code.
5. **AC or WA:** decided by the Compare mode. On WA, the diff shows the lines around the first mismatch.

In an interactive problem, **ILE** comes first, when both programs were waiting for each other. Then whichever of the two finished first decides: an interactor that rejected the answer before your program ended gives **WA**; otherwise the checks above apply to your program, then the interactor's exit code gives **AC** (0) or **WA** (1 or 2). An interactor that crashes, runs out of time or exits with another code gives **Judge error**.

A case with no expected output is shown as **Ran** instead of AC or WA. A case skipped because the run reached its 2-minute budget is shown as **Stopped**.

## Limits

Programs run in your own browser tab, so these caps keep one program from hanging or crashing the page:

| Limit | Value | Why |
| --- | --- | --- |
| Time limit per case | 100 to 10,000 ms | A case is stopped at the time limit × 3 + 0.5 s, so at most 30.5 s |
| Memory limit | 16 to 1024 MB | The program's memory is capped at the limit plus its stack (at most 64 MB) |
| Cases per problem | 20 | |
| Whole run | 2 minutes | Cases not started by then are skipped, so a run ends within about 2 minutes plus one case |
| Output | 64 MB | Longer output gives OLE |

Every program runs in a background worker that is shut down when its case ends, so the page stays responsive even during an infinite loop.

## How it differs from Codeforces

- **Compiler:** Clang 22 targeting WebAssembly, with `-std=c++23` (or `-std=c++20`) and `-O2 -flto=thin -DONLINE_JUDGE -fno-exceptions`. That means:
  - no `try`/`catch`;
  - no `<ext/pb_ds>`;
  - `long` and `size_t` are 32-bit;
  - writing through a null pointer doesn't crash;
  - `<bits/stdc++.h>` is a stand-in that includes the common standard headers but no threading headers. In C++23 it also includes `<print>`, `<expected>`, `<mdspan>`, `<flat_map>` and `<flat_set>`;
  - the standard library is LLVM's libc++, which doesn't have `views::enumerate`, `views::chunk`, `views::slide`, `views::stride`, `views::cartesian_product`, `<generator>` or `<stacktrace>` yet. `std::print`, `std::expected`, `ranges::to`, `views::zip`, `views::adjacent`, `ranges::fold_left` and deducing `this` work.
- **Time:** wall-clock time in your browser. Across the benchmark programs in `bench/`, Skeletal ran between 0.7× and 2.7× as long as native `g++ -O2` on the same machine, and most within 1.5×, so the time limit is tripled. Code dominated by function calls (deep recursion) and `std::sort` are the slowest; GCC optimizes both harder than Clang does for WebAssembly.
- **Memory:** the figure shown excludes the reserved stack.
- **Stack:** a quarter of the memory limit, at most 64 MB. In Chrome, simple recursion fails beyond about 13,000 calls.
- **Browsers:** the tests run in Chromium. Every pull request also runs the end-to-end tests in Firefox, as a check that doesn't block merging. Safari is untested.

## How it works

- **Toolchain download.** The compiler is the `@yowasp/clang` package (Clang and LLD built as WebAssembly). Cloudflare rejects any static file over 25 MiB, and the main compiler file is about 74 MB. So `scripts/prepare-clang.mjs` stores each toolchain file gzipped as `.bin`, and the browser unpacks it.
  - The largest `.bin` file is 21.6 MiB.
  - `.bin` is used rather than `.gz` because some servers add a compression header to `.gz` files.
- **Precompiled header.** Reading the standard headers took most of each compile. `scripts/prepare-clang.mjs` precompiles `src/workers/stdc++.h` for C++20 and C++23 with `-O2`. This takes about 25 s per standard, once, and is cached in `public/clang/`.
  - A compile uses it when the code starts with `#include <bits/stdc++.h>` (blank lines and comments before it are fine), the flags include `-O2`, and the standard is C++20 or C++23.
  - Any `-D` or `-U` macro must be an uppercase name the library headers never use, such as `LOCAL` or `ONLINE_JUDGE`. The build step lists the names they do use, `NDEBUG` and `N` among them. Names starting with `_`, such as `_GLIBCXX_DEBUG`, always compile without it.
  - Otherwise, or if Clang rejects it (which takes under 0.1 s), the code is compiled from source as before. The programs are byte-for-byte the same either way.
  - The browser downloads it at low priority alongside the compiler. A compile waits for it at most 3 s, once.
  - A Run's compile went from about 4 s to about 1 s in Chromium.
- **Programs talking to each other.** `src/services/runner.ts` starts each program in its own worker and stops it at the time limit; the judge and the stress test both use it.
  - For an interactive case it starts `main.cpp` and the interactor together, joined by two pipes in `src/core/pipe.ts`. Each pipe is a 64 KB ring buffer in a `SharedArrayBuffer`. A program that reads from an empty pipe, or writes to a full one, sleeps with `Atomics.wait` until the other side moves, so `cin` blocks just as it does on a judge. `SharedArrayBuffer` needs the cross-origin isolation headers in `public/_headers`.
  - The pipes are reported to WebAssembly as plain files, so the C library buffers output until a flush, as it does with a judge's pipes.
  - Every 100 ms the page checks whether both programs are waiting on each other with nothing moving. If so, both are stopped and the case gets ILE.
  - With small programs, a stress test manages about 15 rounds a second. Each round starts three workers, which share the three compiled modules.
- **clangd.** `@decompme/clangd-wasm-core` is clangd built with Emscripten, with threads. `scripts/prepare-clangd.mjs` copies it to `public/clangd/` (the 82 MB `clangd.wasm` gzipped to 22 MB, under Cloudflare's 25 MiB limit) and adds a module version of its loader.
  - `src/workers/clangd.worker.ts` starts it, writes the C++ and C library headers from the compiler's own `llvm-resources.tar` (already in the browser's cache) and the stand-in `<bits/stdc++.h>` into its in-memory file system, and passes Language Server Protocol messages between it and the page. Its threads are workers loaded from the same site, so the security headers need no change.
  - clangd sees the code as `/work/main.cpp`, with the flags of a Run (`clangdArgs` in `src/core/toolchain.ts`) sent in its `initialize` request; changing the C++ standard updates them without a restart.
  - `src/services/clangd.ts` is a small LSP client that keeps clangd's copy of `main.cpp` in step and drops diagnostics for anything but the latest version. The workspace sends it no edits while cases or a stress test run, then sends the latest code when they finish.
  - Measured with Floyd–Warshall in `main`: cases took about 115 ms with clangd off or idle, and 250 to 340 ms while it was starting up, probably because its work leaves V8 too busy to finish optimizing the program during the warm-up. `src/ui/widgets/intelligence.ts` turns its answers into Monaco's completion, hover, signature help and definition providers for `main.cpp` only, so input files stay plain text.
- **Checking as you type.** `src/services/live-check.ts` waits for a pause, then sends the code to the same compile worker with `-fsyntax-only` and the warning flags a Run uses (`checkArgs` in `src/core/toolchain.ts`), so the precompiled header applies and the messages match a build's. Results for code that has changed since are dropped, and a newer check follows.
  - Checks and builds share one queue in `src/services/compiler.ts`. A build skips any check queued before it. If a check is already running, the build waits for it when the precompiled header applies (at most about 0.2 s); otherwise it stops the worker, since restarting the compiler costs about 0.6 s and the check could take 3 s.
  - The workspace holds checks while a run compiles or runs its cases, and takes the run's own compiler messages as the check for that code.
- **ThinLTO.** Without link-time optimization, large zero-filled global arrays made builds very slow: a 38 MiB array took 37 s. Full LTO fixed that but cut the deepest reachable recursion by about a quarter, so builds use ThinLTO (`-flto=thin`).
- **Stack overflow.** The linker places the stack at the bottom of memory, growing toward address 0. An overflow wrapped the stack pointer to the top of the 4 GiB address space, which crashed the whole Chrome tab.
  - `src/core/stackcheck.ts` rewrites each compiled program to check the stack pointer after every change. An overflow then stops the program with "stack overflow".
- **Recursion depth.** Where the browser supports JSPI (`WebAssembly.promising`), the program runs on its own stack. In Chromium this raised the limit from about 7,000 to about 13,000 simple calls.
- **Output.** Standard output is presented to the program as a file, so it is buffered the way it is when a judge redirects output. Output is compared inside the worker that ran the program, so large outputs don't freeze the page.
- **Warm-up before timing.** V8 first runs WebAssembly with a quick baseline compiler and optimizes a function once it has been called often enough. It never swaps optimized code into a call that is already running, so a loop written directly in `main` ran start to finish on the baseline code: Floyd–Warshall took about 155 ms on every case with its loops in `main` and about 72 ms with the same loops in a helper, against 61 ms native.
  - `src/services/judge.ts` now compiles each program to a `WebAssembly.Module` once and hands that same module to every case's worker. Before the first timed case it runs the program on the first case's input for 100 ms in a throwaway worker, stops it, and waits 150 ms for the optimizer to finish. Every case then starts on optimized code: 65 ms in `main`, 72 ms in a helper.
  - The warm module is kept for the four most recent programs, so running unchanged code again skips the warm-up.
  - `src/services/judge.browser.test.ts` fails if the two shapes drift apart again.
- **Fast `cin` and `cout`.** libc++'s number parsing and printing were 10 to 70 times slower in WebAssembly than native: its character lookup is written for SIMD that the WebAssembly build doesn't have. Reading 700,000 integers with `cin` took 2.6 s; `scanf` took 37 ms.
  - `src/workers/fast-io.cpp` replaces `>>` and `<<` for every integer type, `>>` for `double` and `<<` for floating-point types. The linker swaps them in with `--wrap` (the symbols are listed in `src/core/toolchain.ts`). They read and write the same characters, set the same stream flags and leave the same unread input as libc++; anything else (hex, widths, `showpos`, `hexfloat`) goes to libc++ unchanged. `src/core/fast-io.test.ts` compiles programs with and without it and checks that the output is identical across 41 tricky inputs and every formatting flag.
  - Like GCC's library, `cin` and `cout` go through C's `stdin` and `stdout` until the program calls `ios::sync_with_stdio(false)`, so mixing them with `scanf` and `printf` keeps working. After that call they read and write in 64 KB blocks.
  - `scripts/prepare-clang.mjs` compiles it once with the toolchain; every program links it. The same read now takes about 35 ms, and printing 2,000,000 lines went from 1,138 ms to 97 ms.
- **Unused editor languages.** The `drop-unused-monaco` plugin in `vite.config.ts` replaces Monaco's other languages, its TypeScript, CSS, HTML and JSON services and its language server client with empty modules. Only C++ and plain text are used. The page never loaded them, but the build was 100 files and 14.9 MB; it is now 10 files and 5.2 MB.
- **DOMPurify.** Monaco imports its own bundled copy of DOMPurify 3.4.17, which has two known `SAFE_FOR_TEMPLATES` bypasses.
  - `overrides` in `package.json` raises Monaco's npm dependency to 3.5.1.
  - The `use-npm-dompurify` plugin in `vite.config.ts` points Monaco's import of its bundled copy at that package, in both the build and the dev server.
  - Remove both once Monaco ships DOMPurify 3.5.0 or later.
- **Terminal.** `src/services/shell.ts` is a small shell, drawn with xterm.js by `src/ui/widgets/terminal-session.ts`. It understands only the commands above.
  - `src/core/gpp.ts` picks the source file and the program's name out of a `g++` command line and keeps every other flag as it is. `src/core/explorer.ts` builds Compiler Explorer's requests and reads its answers, and `src/services/explorer.ts` sends them.
  - A compile is a request to `https://godbolt.org/api/compiler/g162/compile` (GCC 16.2 for x86-64) with `filters.binary`, so it links and link errors show, and `skipAsm`. A run is the same request with `executorRequest` and `filters.execute`, and the input as `stdin`; Compiler Explorer caches the build, so running a program again only runs it. Requests go without cookies or a referrer, and with `allowStoreCodeDebug` off.
  - Compiler Explorer calls the source file `<source>` in what it sends back. The terminal puts the file's name back in g++'s messages and in sanitizer reports, but leaves what the program prints as it was.
  - To use another GCC, change `GCC` in `src/core/explorer.ts` to an id from `https://godbolt.org/api/compilers/c++`.
  - `public/_headers` serves every page with `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`, and `vite.config.ts` does the same for `npm run dev`. Nothing needs `SharedArrayBuffer` any more; the headers stay so other sites' windows and resources can't share the page's process. Compiler Explorer answers with `Access-Control-Allow-Origin: *`, so the page can call it under them.
- **Stop.** Stopping a run discards the compile worker. The already-loaded compiler is handed to the next worker, so compiling again doesn't download it again.

## Architecture

The code is in four layers, one folder each, and a layer imports only from the layers before it:

```
core ← workers
core ← services ← ui
```

| Folder | What goes there | It may use |
| --- | --- | --- |
| `src/core/` | Plain logic and data shapes: the problem, its files and limits, the run model, compiler flags, output checks, the saved format, the layout and the editor tabs. It touches no browser API, so the page, the workers and the Node tests all run it. | nothing outside `core/` |
| `src/workers/` | Code that runs in Web Workers: Clang, and running a program for a test case. | `core/` and `@bjorn3/browser_wasi_shim` |
| `src/services/` | Page code outside React: the stores, the workspace and every action the page takes, saving, the compile queue, the judge and the terminal's shell. Only this layer starts workers. | `core/` |
| `src/ui/` | React components. Effects live only in `ui/hooks/`, and Monaco and xterm only in `ui/widgets/`. | `core/`, `services/`, React, and in `ui/widgets/` Monaco and xterm |

`src/main.tsx` loads the saved work, creates the workspace and renders the page.

State lives in stores (`src/services/store.ts`). `src/services/workspace.ts` makes one each for the problem, the run, the editor settings, the panel switches, the layout, the editor tabs and the cursor, saves them, and holds the actions that change them. Components read a store with `useStore` and call workspace actions. They keep only view state, such as which dialog is open, and ask before anything that can't be undone.

`scripts/architecture.test.ts` checks these rules in every `npm test`, so a change that breaks one fails the tests and stops the deploy:

- each layer imports only the layers and packages it may;
- workers start only from `services/`, by URL;
- hooks only in `ui/hooks/`, and effects only there and in `ui/widgets/`;
- browser storage only through `src/services/storage.ts`;
- no page globals in `core/`;
- camelCase names, except `src/core/saved-problem.ts`, which keeps the saved format's snake_case so saved work still loads;
- refs passed as props, not with `forwardRef`;
- every export imported somewhere, and no import cycles;
- no comments.

Each failure says what to do instead. To add a rule, add a test there.

TypeScript runs with `noUncheckedIndexedAccess`, so reading `list[i]` or a regular expression's group gives a value that may be missing, and the code must say what happens then. Most of what Skeletal parses comes from what someone typed: terminal commands, compiler flags, test cases and Compiler Explorer's answers.

## Testing

| Command | What it runs | Time |
| --- | --- | --- |
| `npm test` | The unit tests in Node, including the ones that compile real programs | under a minute |
| `npm run test:browser` | `src/**/*.browser.test.ts` in headless Chromium, one file at a time so timing tests have the CPU to themselves, and clangd's test in a browser of its own afterwards: the judge with real programs (every verdict, stopping, warm-up, fast I/O and interactive problems), stress tests, checks and builds sharing the compiler, clangd, saving to IndexedDB, and one tab saving at a time | about three minutes |
| `npm run test:e2e` | Builds the site, serves it as Cloudflare would, and drives it with Playwright | about two minutes |
| `npm run bench` | Times each program in `bench/programs/` natively with `g++ -O2` and in Skeletal, prints the table, and fails if any program runs past the time allowance or the two Floyd–Warshall shapes differ by more than 35% | a few minutes |

The browser commands need Playwright's Chromium once: `npx playwright install chromium`. They run the full Chromium build, as visitors do, rather than Playwright's lighter headless shell.

On GitHub's shared machines the warm-up is not always enough: in about half the runs, Floyd–Warshall with its loops in `main` took 1.3 to 2 times as long as with its loops in a helper, though every case is within 10% when that test runs on its own. The cause isn't pinned down yet, so that one test in `src/services/judge.browser.test.ts` is retried twice before it fails. To use a Chrome you already have, set `CHROME_PATH`, for example `CHROME_PATH=/usr/bin/google-chrome npm run test:e2e`. The benchmark also needs `g++`.

`e2e/look.spec.ts` checks the colours and sizes that make Skeletal look like VS Code. It also has a screenshot test, which runs only with `VISUAL=1`, because fonts render differently on each machine. The **visual** job in `ci.yml` records the screenshots on GitHub's runner and uploads them as the `screenshots` artifact. To start comparing against them, download that artifact once and commit its `e2e/look.spec.ts-snapshots` folder.

## Project layout

| Path | What it is |
| --- | --- |
| `src/core/problem.ts`, `files.ts`, `limits.ts` | The problem and its cases, file names and sizes, and every limit the page enforces or mentions |
| `src/core/saved-problem.ts` | Writes the saved format and checks everything it reads back |
| `src/core/run.ts`, `verdicts.ts`, `diagnostics.ts`, `format.ts` | Run events and the state they build, verdict names and their order, compiler messages, and how times and sizes are shown |
| `src/core/checkers.ts`, `diff.ts`, `classify.ts` | Compare modes, the mismatch diff, and turning what a run observed into a verdict and a reason |
| `src/core/toolchain.ts`, `pch.ts`, `stackcheck.ts` | Compiler flags and the stream operators the fast I/O replaces, when a compile can use the precompiled header, and the stack-overflow check added to compiled programs |
| `src/core/gpp.ts`, `command.ts`, `explorer.ts` | Reading a `g++` command line, parsing terminal commands, and Compiler Explorer's requests and answers |
| `src/core/protocol.ts` | The messages to and from each worker |
| `src/core/layout.ts`, `tabs.ts`, `prefs.ts`, `symbols.ts` | Which views are turned on and in which area, the open editor tabs, editor settings and the starting template, and the function or type around the cursor |
| `src/workers/compile.worker.ts` | Runs Clang and loads the toolchain |
| `src/workers/run.worker.ts`, `wasi.ts` | Run one program and check its output; run a WebAssembly program with WASI, with pipes and files when asked |
| `src/workers/stdc++.h` | The stand-in `<bits/stdc++.h>` |
| `src/workers/fast-io.cpp` | Fast `cin` and `cout`, linked into every program |
| `src/services/store.ts`, `workspace.ts` | Stores, and the workspace: the page's state and every action on it |
| `src/services/judge.ts`, `compiler.ts` | Judges each case, interactive ones with the interactor; queues and caches compiles, and runs syntax checks between them |
| `src/services/runner.ts`, `src/core/pipe.ts` | Runs a program in its own worker and stops it at the limit, and joins two programs with pipes |
| `src/services/stress.ts` | Runs `gen.cpp`, `brute.cpp` and `main.cpp` until they disagree |
| `src/services/live-check.ts` | Checks the code for errors as you type |
| `src/services/clangd.ts`, `src/workers/clangd.worker.ts`, `src/core/lsp.ts`, `src/core/tar.ts` | Runs clangd in a worker and talks to it; reading its messages, turning its diagnostics into marks, and picking the headers it needs |
| `src/ui/widgets/intelligence.ts` | Connects clangd to the editor |
| `src/services/shell.ts`, `explorer.ts` | The terminal's commands and line editing, and sending compiles and runs to Compiler Explorer |
| `src/services/storage.ts`, `platform.ts`, `download.ts` | Saving in this browser, the system's editor font and modifier key, and downloading the code |
| `src/ui/App.tsx` and the other components | The title bar, the draggable areas (`Workbench`, `Area`), editor tabs and breadcrumbs, the Test cases, Output and Explorer views, the status bar, and the settings and template windows |
| `src/ui/hooks/` | `useStore`, `useEventListener`, `useModal`, `useDismiss`, `useLatest`, `useWindowSize` and `useAddCase` |
| `src/ui/widgets/` | The Monaco editors, their theme and a C++ highlighter that colours code the way VS Code does with the C/C++ extension, and the xterm terminal |
| `src/ui/styles.css` | VS Code's Dark 2026 colours, the editor's Dark+ background and text colours, and every size; the editor and terminal themes read their shared colours from it |
| `scripts/prepare-clang.mjs` | Copies the compiler into `public/clang/` as gzip files and precompiles `<bits/stdc++.h>`; runs before `dev` and `build` |
| `scripts/prepare-clangd.mjs` | Copies clangd into `public/clangd/`; runs before `dev` and `build` |
| `scripts/architecture.test.ts` | Checks the architecture rules above |
| `scripts/headers.test.ts` | Pins what the security headers allow |
| `src/**/*.test.ts` | Tests, each next to the code it tests. `fuzz.test.ts` throws random input at every parser and loader, `stackcheck.test.ts`, `toolchain.test.ts` and `fast-io.test.ts` compile real programs, and the tests in `src/services/` stand in small fakes for the compiler, the workers, the browser's storage and Compiler Explorer |
| `src/**/*.browser.test.ts` | Tests that run in Chromium with the real compiler, workers and IndexedDB |
| `src/core/toolchain.test-support.ts` | Compiles real programs for the tests |
| `e2e/*.spec.ts`, `playwright.config.ts` | End-to-end tests of the built site: running cases, compile errors in the editor, underlines as you type, saving across a reload, stopping a run, stress tests, an interactive problem, two tabs, clangd's completions, hover and parameter hints, the terminal (with Compiler Explorer faked), and the VS Code look |
| `bench/`, `e2e/bench.bench.ts` | The benchmark programs, and the harness that times each one natively and in Skeletal |
| `.github/workflows/bench.yml` | Runs the benchmark every night and shows the table in the run's summary |
| `public/_headers` | Cloudflare rules: the security headers and cross-origin isolation for every page, and a year-long cache for the compiler and clangd |
| `wrangler.toml` | The Cloudflare Worker's name and the folder it serves |
| `.github/workflows/deploy.yml` | Lints, tests and deploys every push to `main` |
| `.github/workflows/ci.yml` | Lints, type-checks, tests and builds every pull request, uploads a preview, and runs the browser tests |
| `.github/dependabot.yml` | Weekly pull requests for newer npm packages and GitHub Actions |
| `.oxlintrc.json` | The linter's rules |

## Not supported yet

- Languages other than C++
- Importing problems from Codeforces
- `testlib.h` checkers and interactors
