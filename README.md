# Skeletal

A browser IDE for Codeforces-style problems. Write C++ next to your test cases, press **Run**, and get a verdict for each case with its time, its memory and a diff around the first mismatch. The page opens with just the editor and the terminal; turn on the test cases in Settings.

**Try it: [skeletal.pages.dev](https://skeletal.pages.dev)**

- **Runs in your browser.** Clang, built as WebAssembly, compiles C++20 or C++23, and each case runs in a sandbox. There is no server, and your code stays on your machine. After the first visit it works offline.
- **Points at the line.** A crash comes with the line it happened on, and a time limit with the lines that took the most time.
- **Checks code as you type**, with optional clangd for completions, hovers and go to definition.
- **Imports from Codeforces**: a bookmark brings a problem's name, limits and samples.
- **Judges with your own checker or interactor**, for problems with many right answers and for interactive ones. `testlib.h` is built in.
- **Asks real g++ too**, through [Compiler Explorer](https://godbolt.org/): **Check with GCC** runs a case with the version that Codeforces has, and the terminal takes any g++ command. Nothing else sends your code anywhere.
- **Looks like VS Code, and saves nothing.** Your code, cases and settings last until you close or reload the page. Ctrl/⌘ + Shift + S keeps a problem in one file, and Ctrl/⌘ + O brings it back.

| Keys | Action |
| --- | --- |
| Ctrl/⌘ + Enter | Run every case |
| Ctrl/⌘ + Shift + Enter | Run only the cases that didn't pass |
| Ctrl/⌘ + S | Download the code as a `.cpp` file |
| Ctrl/⌘ + Shift + S, Ctrl/⌘ + O | Download the whole problem, or open one |
| Ctrl + ` | Show or hide the terminal |
| Ctrl/⌘ + Shift + B | Type your g++ command in the terminal |

The [documentation](https://skeletal.pages.dev/docs) covers importing problems, verdicts, speed, limits, checkers, interactors, the terminal, and how Skeletal differs from Codeforces.

## Development

You need Node.js 22.19 or newer, and Rust from [rustup](https://rustup.rs), which reads the version from `rust-toolchain.toml`.

```bash
rustup toolchain install
npm ci
npm run dev
```

The first start takes about a minute, because it builds the engine and precompiles the standard headers. Then open http://localhost:5173.

| Command | What it does |
| --- | --- |
| `npm run lint` and `npm run typecheck` | Run oxlint and TypeScript |
| `npm run build-engine` | Builds the engine again after a change in `crates/` |
| `npm run prepare-files` | Also makes the compiler's files again after a change in `cpp/` or `crates/site/` |
| `cargo site docs` | Writes the documentation page again after a change in `docs/manual.md` |
| `npm run lint:rust` | Runs rustfmt and Clippy |
| `npm run test:rust` | Tests everything in `crates/` |
| `npm test` | Unit tests in Node, in a few seconds |
| `npm run test:compile` | Compiles and runs real programs with the site's Clang, in Node |
| `npm run test:browser` | Tests the judge, the compiler and clangd in Chromium |
| `npm run test:parity` | Runs contest programs in Chromium and compares them with GCC |
| `npm run test:e2e` | Builds the site and drives it with Playwright |
| `npm run bench` | Times the programs in `bench/` against native `g++ -O2` |

The last three need `npx playwright install chromium` once, or `CHROME_PATH` set to a Chrome you already have.

Nearly everything is written in Rust and runs as WebAssembly: the page itself, what builds programs and runs them in a sandbox, and what judges them. JavaScript is left where a browser or a library asks for it, and `npm test` fails if one of its folders imports from another that it shouldn't:

| Folder | What goes there |
| --- | --- |
| `crates/` | The page and the engine, in Rust, and `crates/site` and `crates/manual`, which build the site and its documentation |
| `cpp/` | The C++ that goes into the visitor's own program |
| `src/engine/` | What the build makes from `crates/`: the modules, and a script for the page's |
| `src/shared/` | What the page and the workers both need |
| `src/workers/` | Clang, clangd, and running programs |
| `src/page/` | Monaco, xterm.js, and what else only a script can do for the page |
| `tests/` | Tests of the judge, the compiler and clangd in a real browser |

[How it works](docs/how-it-works.md) explains the design, and why each part is in the language it's in.

## Deploying

Every push to `main` is tested, deployed to Cloudflare Pages and checked there, and pull requests get a preview. [Deploying](docs/deploying.md) covers the setup.

## Security

[SECURITY.md](SECURITY.md) covers the sandbox, what Compiler Explorer receives, the security headers and the limits.

## License

[MIT](LICENSE), except for what the build downloads: Clang and clangd (Apache 2.0 with LLVM exceptions), `testlib.h` (MIT), and `pb_ds` from GCC (GPL 3 with the GCC Runtime Library Exception, which lets a program that includes it have any license).
