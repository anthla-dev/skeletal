# Guide

## Cases and verdicts

A case passes when your program's output matches its **Expected output**. Leave that empty to just run the case; **Use as expected output** then copies what was printed into it.

If the code doesn't compile, every case gets a compilation error. Otherwise the first row that applies decides:

| Verdict | When |
| --- | --- |
| Time limit exceeded | The run took more than three times the time limit. It is stopped half a second after that. |
| Output limit exceeded | It printed more than 64 MB. |
| Memory limit exceeded | It went over the memory limit, or an allocation failed. Global arrays too big for the limit get this before anything runs. |
| Runtime error | It crashed or returned a non-zero exit code. The reason says why: out-of-bounds access, division by zero, a failed assert, a stack overflow. |
| Accepted or Wrong answer | Settings chooses how output is compared: by tokens, by tokens ignoring case, as numbers with a tolerance, by lines ignoring trailing spaces, or exactly. |

The time limit is tripled because WebAssembly is slower: the programs in `bench/` take 0.7 to 2.7 times as long as with native `g++ -O2`.

| Limit | Value |
| --- | --- |
| Time limit | 100 ms to 10 s |
| Memory limit | 16 MB to 1024 MB, plus a stack of a quarter of that, up to 64 MB. The memory shown leaves the stack out. |
| Cases | 20, with up to 8 MB in each input and expected output |
| Files | 50, up to 4 MB each and 32 MB in all |
| One run | No new case starts after 2 minutes; the rest show **Stopped** |

## Files

**+** beside the editor tabs adds a test input, named `in1`, `in2` and so on, which the terminal can read. Double-click a tab to rename it.

Closing a tab deletes its file. If there is something in it, Skeletal asks first. `main.cpp` can't be closed.

The **Explorer** on the left lists every file. You can turn it off in Settings, under **Panels**; every file then has a tab.

## Stress tests

Use **+** beside the editor tabs to add `gen.cpp`, which prints a random input, and `brute.cpp`, a slow solution you trust. **Stress test** then runs `gen.cpp`, `brute.cpp` and `main.cpp` in turn until `main.cpp` crashes or disagrees, for up to 1,000 rounds or 60 seconds.

- `gen.cpp` gets the round number as `argv[1]`. Seed with it, as in `mt19937 rng(atoi(argv[1]))`. It can print up to 1 MB.
- The first input that breaks `main.cpp` becomes a case, with `brute.cpp`'s output as expected, and runs straight away. If there is no room for another case, the input goes in a file named `stress-in`.

## Interactive problems

Set **Compare output** to **Interactive, with interactor.cpp** and add a file with that name. For each case the two programs run together, and each reads what the other prints.

- The interactor finds the case's input in `input.txt`, and your answer, if you typed one, in `answer.txt`.
- It exits with 0 to accept, or with 1 or 2 to reject. What it prints to `cerr` is shown with the verdict.
- Flush after every line, with `endl` or `cout.flush()`. If both programs end up waiting for each other, the case gets **Idleness limit exceeded**.
- An interactor that crashes, runs out of time or exits with any other code gives **Judge error**.

## The terminal

`g++` in the terminal is GCC 16.2 on Compiler Explorer. What you compile or run there is sent to godbolt.org; nothing else in Skeletal is.

Ctrl/⌘ + Shift + B, or **g++** at the top of the panel, types your g++ command at the prompt. Enter runs it. You can change it in Settings, under **Editor**; the default is:

```bash
g++ -std=c++20 -O2 -Wall -Wextra -Wshadow -DLOCAL -D_GLIBCXX_DEBUG -fsanitize=address,undefined -g main.cpp -o main
```

Then run the program:

```bash
./main < in1
./main < in1 > out1
```

- The command is typed as you saved it, so its `-std` doesn't follow the C++20/C++23 picker. End it with `&& ./main < in1` to run a test as well.
- The default flags are for finding mistakes, not for speed. The programs in `bench/` took about 4 times as long as with `-O2` alone, and one took 135 times as long, so use small inputs here and **Run** for big ones. They also use more stack: with 8 MB of it, a DFS overflowed at about 11,000 calls, which Codeforces allows.
- `./main` alone asks for the input first; Ctrl+D sends it. The program can't wait for more while it runs.
- A program is stopped after 20 seconds or 1 MB of output, which are Compiler Explorer's limits.
- `code in1` opens a file in a tab, and `help` lists the other commands. `&&`, `;`, `<`, `>` and `>>` work; pipes don't.

## Errors as you type, and clangd

Clang checks the code half a second after you stop typing and underlines what it finds. The first check, or the first **Run**, downloads the compiler: about 45 MB, once. Checks wait while cases run, so they don't affect the times.

**Code intelligence with clangd**, in Settings, adds completions, hovers, parameter hints and F12 to go to a definition. It is off by default because it downloads 22 MB, uses a few hundred MB of memory, and takes about 20 seconds to start each time the page opens. Cases run slower until about 15 seconds after that.

## Saving

Your code, cases, files and settings are saved in this browser as you type. Clearing the site's data deletes them. **New problem** replaces the problem and keeps your editor settings.

Only one tab saves at a time. A second one says **Not saved: open in another tab**, and **Use this tab** loads what the first one saved and takes over.

## Differences from Codeforces

- The compiler is Clang 22 for WebAssembly. There is no `try` or `catch` and no `<ext/pb_ds>`, `long` and `size_t` are 32-bit, and writing through a null pointer doesn't crash.
- `<bits/stdc++.h>` comes from LLVM's libc++, which doesn't have `<generator>`, `<stacktrace>`, or `views::enumerate`, `chunk`, `slide`, `stride` and `cartesian_product` yet.
- Chrome stops simple recursion at about 13,000 calls, whatever the size of the stack.
- `testlib.h`, other languages and importing problems aren't supported.

Skeletal is tested in Chromium. Its end-to-end tests also run in Firefox, but don't block a merge there. Safari is untested.
