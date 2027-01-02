# Skeletal documentation

Write C++ beside your test cases, press Run, and get a verdict for each one, as on Codeforces. This page explains how verdicts are decided, what each part does, and where Skeletal differs from the real judge.

- **You get {time_allowance} times the time limit**

  Your program runs as WebAssembly, which is often slower than native code. A case fails on time only past that, and says {SLOW} from the limit on.

  [How the speed compares](#speed)

- **Nothing is saved**

  Your code and cases are gone once you close or reload the page. *Ctrl/⌘ + Shift + S* keeps them in a file. Only the terminal and Check with GCC send code anywhere.

  [Saving and privacy](#privacy)

- **Run uses Clang, not GCC**

  size_t has 32 bits there, for example. The terminal has real g++ for a second opinion.

  [All the differences](#codeforces)

## Getting started {#start tab=Start}

1. **Write your solution** in `{source}`. A new problem opens with a starting template, which you can change in Settings.
2. **Add the samples.** [Import](#import) brings them from Codeforces and turns on **Test cases**. Or turn that on in Settings, paste one into **Input** and its answer into **Expected output**, and press **Add case** for the next, up to {max_cases}.
3. **Press Run all cases.** The first run also downloads the compiler, about 35 MB. Your browser keeps it for next time.
4. **Submit it on Codeforces** when every case passes. Paste your code there, or press **Download .cpp** and upload that file.

Skeletal holds one problem at a time and [saves nothing](#privacy). **New problem** clears the code, the cases, the files and the limits, and **Undo** beside it brings the last problem back, once. Reloading the page clears your settings too.

### Coming back to a problem {#problem-files}

*Ctrl/⌘ + Shift + S* downloads the code, the cases, the files and the limits as one file. *Ctrl/⌘ + O* opens that file again later, or on another computer. The verdicts aren’t in it, so run the cases again.

### Keyboard shortcuts {#keys}

| Keys | What they do |
| --- | --- |
| *Ctrl/⌘ + Enter* | Run every case, with **Test cases** turned on in Settings |
| *Ctrl/⌘ + Shift + Enter* | Run only the cases that didn’t pass |
| *Ctrl/⌘ + S* | Download the code as a .cpp file |
| *Ctrl/⌘ + Shift + S* | Download the whole problem |
| *Ctrl/⌘ + O* | Open a downloaded problem |
| *Ctrl + \`* | Show or hide the terminal |
| *Ctrl/⌘ + Shift + B* | Type your g++ command in the terminal |
| *F12* | Go to a definition, with clangd turned on |
| *Ctrl + /Shift + M* | Make Tab leave the editor instead of indenting, and back |

In the editor, most VS Code keys work too, such as *Ctrl/⌘ + /* to comment out a line.

Everything works without a mouse. Arrow keys move between tabs, files and menu items, and resize a panel when the line beside it has the focus. On a tab, Enter opens it, F2 renames it and Delete closes it.

## Importing a problem {#import tab=Import}

**Import**, at the top of the page, gives you two ways to bring in a problem from Codeforces, so that you don’t copy each sample by hand.

- **A bookmark.** Drag **Import into Skeletal** to your bookmarks bar once. From then on, click it while a problem is open on Codeforces, and the problem opens here in a new tab. If you don’t see the bar, *Ctrl/⌘ + Shift + B* shows it.
- **Copy and paste.** On the problem’s page, press *Ctrl/⌘ + A* and *Ctrl/⌘ + C*. Then open **Import** and press *Ctrl/⌘ + V*.

| What comes along | Good to know |
| --- | --- |
| The name and both limits | Limits outside [what Skeletal allows](#limits) are moved inside, and you are told. |
| The samples | They go into **Test cases**, which importing turns on. Codeforces shows no other tests, so passing them doesn’t mean that your solution is right. |
| How to compare the output | **{tokens_ci}**, **{float}** or **{interactive}**, if the statement asks for it. If several answers are right, add a [checker](#checkers) yourself. |

Pages in English and Russian both work. An interactive problem also needs your own [{interactor}](#interactive). Pasting replaces the problem you have open, unless you keep its code, and **Undo** brings it back.

## Verdicts {#verdicts tab=Verdicts}

A case passes when your program prints what its **Expected output** says. Leave that empty to just run the case. **Use as expected output** then copies what was printed into it.

The first verdict in this list that fits is the one you get:

| Verdict | When |
| --- | --- |
| {verdict CE} | The code doesn’t compile, so no case runs. **Output**, once you turn it on in Settings, shows the compiler’s messages. |
| {verdict TLE} | It ran for more than {time_allowance} times the time limit. Skeletal stops it {grace_ms} ms after that. |
| {verdict OLE} | It printed more than {output_size}. |
| {verdict MLE} | It went over the memory limit, or an allocation failed. Global arrays too big for the limit get this before anything runs. |
| {verdict RE} | It crashed or returned a non-zero exit code. The reason says why, such as a division by zero, a failed assert or a stack overflow. Below it are links to the line that crashed and the lines that called it. Safari only knows the function. |
| {verdict RAN} | There is no expected output to compare with. |
| {verdict WA} | The output doesn’t match. Skeletal shows the lines around the first difference. |
| {verdict SLOW} | The output matches, but it ran for longer than the time limit. It may still be fast enough on Codeforces. See [Speed](#speed). |
| {verdict AC} | The output matches. |

After the first case that takes too long, Skeletal runs your program again for up to three seconds and notes where it is. Links below the verdict then show the lines that took the most time. That works for every problem except interactive ones.

A case shows {verdict SKIP} if you press **Stop** before it finishes, or if the run has already taken {run_minutes} minutes when its turn comes.

![A wrong answer. The sentence names the first difference, and the table shows the lines around it.](wrong-answer)

### How output is compared {#comparing}

Choose this for each problem in Settings, under **Compare output**.

| Setting | A case passes when |
| --- | --- |
| {tokens} | The same words and numbers come in the same order, however they are spaced. This is the default. |
| {tokens_ci} | As above, but YES and yes count as the same. |
| {float} | Numbers may be off by the tolerance, as an absolute or a relative error. It starts at {tolerance}. Everything else must match. |
| {lines} | Every line matches, apart from spaces at the end of a line and empty lines at the end. |
| {exact} | The output is identical, down to the last space and newline. |
| {custom} | Your own checker accepts it. Use this when a problem has many right answers. See [Checkers](#checkers). |
| {interactive} | Your own interactor accepts it. See [Interactive problems](#interactive). |

## Speed {#speed tab=Speed}

Your program runs as WebAssembly, which is often slower than native code. So Skeletal says **{TLE}** only past {time_allowance} times the limit, and **{SLOW}** between the limit and that. The time shown on a case is the real one, in your browser and on your computer.

```speed-chart
deep-recursion   83 ms  173 ms  DFS along a path of 500,000 nodes, 5 times
recursion        72 ms  112 ms  Recursive Fibonacci of 38
matrix-mod      148 ms  180 ms  Multiply 500 × 500 matrices
set-ops         311 ms  357 ms  1,000,000 set operations
sieve           404 ms  436 ms  Sieve up to 10,000,000, 8 times
floyd-helper    384 ms  385 ms  Floyd–Warshall, in a function
floyd-main      389 ms  386 ms  Floyd–Warshall, 800 nodes
grid-bfs         64 ms   59 ms  BFS on a 3,000 × 3,000 grid
lcs-main        101 ms   78 ms  LCS of two 5,000-letter strings
write-lines     110 ms   72 ms  Print 2,000,000 lines
hash-map        214 ms  136 ms  2,000,000 hash map updates
read-ints        56 ms   35 ms  Read 700,000 integers
sort            278 ms  142 ms  Sort 3,000,000 numbers
```

What it means
: A case that is accepted, but slow, can go either way on Codeforces. Press [Check with GCC](#gcc) below it to see how native code does.

How to read it
: A bar that ends at 1× took as long as native code, and one at 2× took twice as long. Only the very deep recursion takes twice as long, and the allowance of {time_allowance}× leaves room for programs that do worse.

How it was measured
: Chrome 159 and GCC 13.3 on a 2.1 GHz Intel Xeon, in December 2026. The times are medians of 3 rounds of 3 runs. `npm run bench` repeats it with [the same programs]({repository}/tree/main/bench/programs).

### How long a run takes to start {#waiting}

| When you press Run | Time to the first verdict |
| --- | --- |
| The first time ever | The download, about 35 MB, and then about 1.5 seconds |
| The first time with `try`, `catch` or `throw` | Another 16 MB, for a compiler that handles them |
| On a later visit, in the first 2 seconds | About half a second, while the compiler starts |
| After changing the code | About 0.2 seconds |
| Without changing it | Under 0.1 seconds, because the program is kept |

These are for a short program and one small case, on the same computer as the chart.

Start your code with `#include <bits/stdc++.h>`. Skeletal has that header ready, so most programs are built in 0.2 to 1 second. With a `#define` above it, the header is read from the start each time, which takes several seconds. Comments and `#pragma GCC optimize` above it are fine.

## Limits {#limits tab=Limits}

You set the time and memory limits for each problem in Settings. The rest are fixed.

| What | Limit |
| --- | --- |
| Time limit | {min_time} to {max_time} ms. It starts at {start_time} ms. |
| Memory limit | {min_memory} to {max_memory} MB. It starts at {start_memory} MB. |
| Stack | As much as the memory limit, up to {max_stack} MB. It comes on top of the limit, and the memory shown on a case leaves it out. |
| Cases | {max_cases}, with up to {case_size} in each input and each expected output |
| A case’s text box | {box_lines} lines or {box_size}. A longer text shows its first lines, and **Open in editor** shows all of it. |
| Files | {max_files}, up to {file_size} each and {files_size} in all |
| A problem file | {problem_file_size}. Only very large cases come near it. |
| Output of a program | {output_size}. A case shows the first {shown_output_size} of it. |
| One run | No new case starts after {run_minutes} minutes |

## Checkers {#checkers tab=Checkers}

Some problems have many right answers, such as “print any two numbers whose sum is n”. A checker is a program that decides whether yours is one of them. In Settings, set **Compare output** to **{custom}**, and press **Make {checker} from an example** below it.

```cpp {checker}
{checker_example}
```

`testlib.h` is the library that Codeforces problems use, so a problem’s own checker works here as it is. You don’t have to add the file. Interactors can use it too.

### What a checker gets {#checker-files}

| testlib.h | File | What is in it |
| --- | --- | --- |
| `inf` | `input.txt` | The case’s input |
| `ouf` | `output.txt` | Everything your program printed |
| `ans` | `answer.txt` | The case’s answer. You can leave it empty if the checker doesn’t read it. |

Without `testlib.h`, open the files yourself. Their names are also the program’s arguments, in this order. What the checker prints to `cerr` shows on the case if the answer is wrong.

### How it decides {#checker-codes}

| testlib.h | Exit code | Verdict |
| --- | --- | --- |
| `_ok` | 0 | {AC} |
| `_wa`, `_pe` | 1 or 2 | {WA} |
| `_pc`, `_points` | 50 and up, or 7 | {WA}, because it is only a part of the points |
| `_fail` | 3, and any other | {IE}. The fault is in the checker or in the answer, not in your solution. |

## Interactive problems {#interactive tab=Interactive}

In an interactive problem, your program talks to another one. To test one here, you write that other program, the interactor. In Settings, set **Compare output** to **{interactive}**, and press **Make {interactor} from an example** below it.

![{interactor} reads the case from input.txt and answer.txt. It and {source} read what the other prints. Its exit code is the verdict: 0 accepts, 1 or 2 rejects.](interaction)

```cpp {interactor}
{interactor_example}
```

This one answers a guessing game. The case’s input is the secret number.

- It finds the case’s input in `input.txt`, and your answer, if you typed one, in `answer.txt`.
- It exits with 0 to accept, or with 1 or 2 to reject. If it rejects, the case shows what it printed to `cerr`.
- After a run, **Transcript** shows what both programs printed, side by side, even if one of them had to be stopped. A line that isn’t there was never flushed.
- It can use [`testlib.h`](#checkers). A Codeforces interactor works as it is, though nothing reads what it writes to `tout`.
- Both programs must flush after every line, with `endl` or `cout.flush()`. If each ends up waiting for the other, the case gets **{ILE}**.
- If the interactor crashes, runs out of time or exits with any other code, the case gets **{IE}**. The fault is in the interactor, not in your solution.

## The terminal {#terminal tab=Terminal}

`g++` in the terminal is the real one: GCC {gcc}, running on [Compiler Explorer](https://{explorer_host}). That site gets [the code you compile there](#sent). Use it for its warnings, and for checks that find bugs **Run** can’t see. Here it finds a sum too big for an `int`:

```session
$ ./main < in1
-1294967296
main.cpp:11:13: runtime error: signed integer overflow: 1000000000 + 2000000000 cannot be represented in type 'int'
```

### Your g++ command {#command}

*Ctrl/⌘ + Shift + B*, or **g++** at the top of the panel, types your g++ command at the prompt. **Test in1** beside it types the command that runs your program on the file `in1`, which you add with **+** beside the editor tabs. Enter runs either one. Press **g++** and then **Test in1** to get both on one line.

You can change the command in Settings, and end it with `&& ./main < in1` to compile and test in one go. This is the default:

```command
{compile_command}
```

| Flag | What it does |
| --- | --- |
| `-std=c++20` | Picks the C++ version. It doesn’t follow the C++20 or C++23 choice beside the problem’s name. |
| `-O2` | Optimizes, as Codeforces does. Without it, g++ misses some variables that are used before they are set. |
| `-Wall -Wextra` | Warn about likely mistakes, such as a variable that is never set, or an `int` compared with `v.size()`. |
| `-Wshadow` | Warns when a variable hides another one with the same name. |
| `-DLOCAL` | Defines `LOCAL`, so code inside `#ifdef LOCAL` runs here but not on Codeforces. |
| `-D_GLIBCXX_DEBUG` | Checks how you use the standard library: `v[n]` past the end, a sort that compares with `<=`, `front()` of an empty queue. |
| `-fsanitize=address` | Stops at a read or write outside an array, or in memory already freed. |
| `-fsanitize=undefined` | Reports `int` overflow, shifts that are too long, and indexes outside a fixed-size array. |
| `-g` | Adds line numbers to those reports. |

Adding `-Wconversion` also catches a `long long` stored in an `int`.

### Commands {#commands}

| Command | What it does |
| --- | --- |
| `g++ main.cpp -o main` | Compiles a file. The files it includes go with it. |
| `g++-13` | The same with GCC {gcc_cpp20}, which Codeforces has for C++20. `g++-14` is its {gcc_cpp23} for C++23. |
| `./main < in1` | Runs the program on the file `in1` |
| `./main < in1 > out1` | Writes what it prints to the file `out1`. `>>` adds to the end instead. |
| `./main` | Asks for the input first. *Ctrl + D* sends it, and *Ctrl + C* gives up. |
| `time ./main < in1` | Also shows how long the program took |
| `code in2` | Opens a file in the editor, and makes it if there is none |
| `ls` | Lists your files and compiled programs |
| `cat in1`, `rm in1` | Prints or deletes a file |
| `echo 5 > in2` | Writes a line to a file |
| `clear`, `help` | Clears the screen, or lists the commands |

Join commands with `&&` or `;`. Pipes don’t work. The up arrow brings back earlier commands, and Tab completes names.

### What to watch for {#terminal-limits}

- The default flags are for finding mistakes, not for speed. Typical programs took about 4 times as long as with `-O2` alone, and one took 135 times as long. Use small inputs here, and **Run** for big ones.
- They also use more stack. With 8 MB of it, a DFS overflowed at about 11,000 calls, which Codeforces allows.
- A program is stopped after 20 seconds, 32 KB of output or 200 MB of memory. It gets half a processor core, so it can take twice as long as on a whole one. Those are Compiler Explorer’s limits.
- The program can’t wait for more input while it runs, so interactive problems don’t work here.

## The editor {#editor tab=Editor}

The editor is Monaco, the one inside VS Code, with VS Code’s colors and most of its keys.

### Files {#files}

**+** beside the editor tabs adds a test input, named `in1`, `in2` and so on, which the terminal can read. Double-click a tab to rename it. Every file has a tab. Turn on the **Explorer** in Settings to list them on the left instead.

Closing a tab deletes its file. If there is something in it, Skeletal asks first. `{source}` can’t be closed.

Code can use the other files too. `#include "lib.h"` finds your file `lib.h`, with **Run** and in the terminal. Codeforces takes only one file, so paste a header’s code into `{source}` before you submit.

A large test case opens here too, in a tab such as **Case 1 input**. What you change there changes the case, and closing the tab keeps it.

### Errors as you type {#checks}

Clang checks `{source}` half a second after you stop typing and underlines what it finds, in the files it includes too. It doesn’t check other files. The first check downloads the compiler, if you haven’t run anything yet. Checks wait while cases run, so they don’t affect the times.

### Completions with clangd {#clangd}

**Code intelligence with clangd**, in Settings, adds real completions, hovers, parameter hints and **Go to Definition** in `{source}`. It is off at first because it is heavy: it downloads 14 MB, uses a few hundred MB of memory, and takes about 20 seconds to start. Cases run slower until about 15 seconds after that. Settings says when it is ready, or why it stopped.

Completions and parameter hints show up as you type once **Autocomplete suggestions while typing** is on too. Without it, *Ctrl + Space* brings up completions.

### Panels and settings {#layout}

Only the terminal is on at first. Settings turns on the other panels: the Explorer, Test cases and Output. Drag a panel’s tab to move it to the left, the right or the bottom, or right-click it. The arrow on a panel folds it away, and Settings can turn it off. Settings also has autocomplete, the minimap, the tab size, the font size, the starting template and your g++ command. They all go back to the defaults when you reload the page.

## Saving and privacy {#privacy tab=Privacy}

Skeletal saves nothing. Your code, cases, files and settings last until you close or reload the page, and your browser asks before it lets your work go. If something on the page breaks, you get a screen that still lets you download the problem. If the whole tab crashes, nothing asks, so [download the problem](#problem-files) if you want to keep it.

Each tab is separate, so two tabs can hold two problems.

### What stays in your browser {#offline}

Only the site’s own files, never anything of yours. They take about 140 MB, and clangd adds 80 MB. That way you don’t download the 35 MB compiler on every visit, and Skeletal opens without a connection. To remove them, delete the data for this site in your browser’s settings. Chrome also has the compiler in its cache, ready to run, which can take another 300 MB. That goes when you clear the cache.

Without a connection, everything works that you have used once before, except `g++` in the terminal and **Check with GCC**, which need {explorer_host}. So run something once before a flight, in the C++ version you’ll use.

### What leaves your computer {#sent}

| What you do | What is sent |
| --- | --- |
| Run cases | Nothing |
| Type code, with or without clangd | Nothing |
| Import a problem | Nothing. The bookmark puts it after the `#` of an address, which browsers keep to themselves. Your history may list that address. |
| Check with GCC | main.cpp, the files it includes and the input of that case, to {explorer_host} |
| `g++` in the terminal | The file you compile, the files it includes and the flags, to {explorer_host} |
| `./main` in the terminal | The same, and the program’s input, to {explorer_host} |

Compiler Explorer is a separate service with a privacy policy of its own, so use neither the terminal nor **Check with GCC** for code that must stay private. [The security notes]({repository}/blob/main/SECURITY.md) have the details.

## Differences from Codeforces {#codeforces tab=Codeforces}

**Run** compiles with Clang for WebAssembly, and Codeforces uses GCC on Windows. Most solutions behave the same on both. These are the differences you are most likely to meet:

| What | Run | Codeforces |
| --- | --- | --- |
| Compiler | {clang}, with LLVM’s libc++ | GCC {gcc_cpp20} for C++20 and {gcc_cpp23} for C++23, in December 2026 |
| `<ext/rope>` | Missing. `<ext/pb_ds>` works. | Works |
| `size_t` | 32 bits, so `v.size() * v.size()` can overflow | 64 bits |
| AVX instructions | `<immintrin.h>` doesn’t compile. The pragmas are ignored. | Work |
| Recursion | Over a million simple calls, but only 10,000 to 30,000 in a browser from before autumn 2026 | 256 MB of stack |
| Newer parts of C++23 | No `<generator>`, and no `enumerate`, `chunk`, `slide`, `stride` or `cartesian_product` in `views` | All there |

The output can also differ where the C++ standard leaves a choice: the order of an `unordered_map`, the order of equal elements after `sort`, the numbers that `rand()`, `shuffle` and `uniform_int_distribution` pick, and the text of `what()`. A solution that depends on these isn’t safe on Codeforces either.

`long` has 32 bits on both, but 64 in the terminal, which runs on Linux. `long long` has 64 everywhere.

### Check with GCC {#gcc}

Press **Check with GCC** below a case to see what the version on Codeforces makes of it. It gets the same verdicts as **Run**, except that the time is of native code on half a processor core. So Skeletal says **{TLE}** only past {core_slowdown} times the limit, and **{SLOW}** between the limit and that.

Your code and the case’s input go to [Compiler Explorer](https://{explorer_host}) for that, which runs them on Linux. It keeps 32 KB of output and gives a program 200 MB of memory, so a case that needs more of either gets no verdict. It doesn’t say how much memory a program took, and it can’t run interactive problems.

### Other languages and submitting {#others}

Skeletal doesn’t do other languages, and it can’t submit for you. Paste your code on Codeforces, or upload the file from **Download .cpp**.

## Common questions {#questions tab=Questions}

### Why does my code pass here but fail on Codeforces? {#passes-here}

Codeforces has tests you haven’t tried. If you can see the one that failed, add it as a case. If not, try the smallest and the largest inputs that the limits allow. If it passes here, run it in the terminal with your g++ command, which finds mistakes that only some compilers forgive.

### Why does my code fail here but pass on Codeforces? {#fails-here}

Usually because of one of [these differences](#codeforces): `size_t` overflowing at 32 bits, or a header that only GCC has. Press [Check with GCC](#gcc) below the case to find out.

### Does anyone see my code? {#private}

Not from **Run**, which works inside your browser. The terminal and **Check with GCC** are different: they send your code to Compiler Explorer. See [what leaves your computer](#sent).

### Why is the first run so slow? {#slow-start}

It downloads the C++ compiler, about 35 MB. Your browser keeps it, so later runs start in [less than a second](#waiting).

### Does it work without internet? {#connection}

Yes, once you’ve run something. Only the terminal and **Check with GCC** need a connection. See [what stays in your browser](#offline).

### Are the times the same as on Codeforces? {#times}

No. They are what your program took as WebAssembly on your own computer. [The chart](#speed) shows how that compares with native code.

### How do I print debug output that Codeforces won’t see? {#debug}

Put it inside `#ifdef LOCAL`:

```cpp
#ifdef LOCAL
    cerr << "x = " << x << endl;
#endif
```

Your g++ command in the terminal defines `LOCAL`, and Codeforces doesn’t. **Run** doesn’t either. Like Codeforces, it defines `ONLINE_JUDGE`.

### Why does the terminal say that assert was not declared? {#assert}

GCC 16 took `assert` out of `<bits/stdc++.h>`. Add `#include <cassert>`. **Run** and Codeforces don’t need it.

### Is my work saved? {#saved}

No. It lasts until you close or reload the page, and your browser asks first. *Ctrl/⌘ + Shift + S* keeps all of it [in one file](#problem-files), which *Ctrl/⌘ + O* brings back.

### What do I do when it says that something broke? {#broke}

Press **Download problem** first, then **Try again**. That keeps your code, cases, files and settings, and clears the verdicts. The message on that screen says what went wrong, so please [report it](#report).

### Which browsers does it work in? {#browsers}

Recent versions of Chrome, Edge, Firefox and Safari. Every change is tested in Chrome, Firefox and WebKit, the engine inside Safari. In a version from before autumn 2026, [recursion can’t go as deep](#codeforces). The editor is made for a computer screen, not a phone.

### How can a browser run C++? {#how}

The Clang compiler has itself been compiled to WebAssembly, which browsers run at close to native speed. It turns your code into WebAssembly too, and each case runs in a sandbox, apart from the page. [How it works]({repository}/blob/main/docs/how-it-works.md) goes into detail.

### Where do I report a problem? {#report}

On [GitHub]({repository}/issues). Skeletal is open source, under the MIT license.
