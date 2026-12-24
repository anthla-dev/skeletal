import { ConsoleStdout, File, OpenFile, WASI } from '@bjorn3/browser_wasi_shim';
import { describe, expect, it } from 'vitest';
import { FileStdout } from '../workers/wasi';
import { FAST_IO_SYMBOLS, PROGRAM, RUNTIME, clangArgs } from './toolchain';
import { compileFiles } from './toolchain.test-support';

const withoutFastIo = (args: string[]) =>
  args.filter((a) => a !== RUNTIME && !FAST_IO_SYMBOLS.some((symbol) => a === `-Wl,--wrap=${symbol}`));

async function build(source: string, fast: boolean): Promise<WebAssembly.Module> {
  const args = clangArgs(256, 'c++23');
  const { out, log } = await compileFiles(source, fast ? args : withoutFastIo(args));
  const wasm = out?.[PROGRAM];
  if (!(wasm instanceof Uint8Array)) throw new Error(`compiling failed:\n${log}`);
  return WebAssembly.compile(wasm as BufferSource);
}

async function run(module: WebAssembly.Module, input: string): Promise<{ stdout: string; ms: number }> {
  let stdout = '';
  const decoder = new TextDecoder();
  const runtime = new WASI(['main'], [], [
    new OpenFile(new File(new TextEncoder().encode(input))),
    new FileStdout((b) => { stdout += decoder.decode(b, { stream: true }); }),
    new ConsoleStdout(() => {}),
  ]);
  const instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: runtime.wasiImport as never });
  const started = performance.now();
  runtime.start(instance as never);
  return { stdout, ms: performance.now() - started };
}

async function both(source: string, input: string) {
  const [fast, plain] = await Promise.all([build(source, true), build(source, false)]);
  return { fast: (await run(fast, input)).stdout, plain: (await run(plain, input)).stdout };
}

const STATE = `#define STATE(s) (s).good() << (s).eof() << (s).fail() << (s).bad()`;

const READ_EVERY_TYPE = `#include <bits/stdc++.h>
${STATE}
template <class T> void probe(const std::string& line, const char* name) {
  std::istringstream in(line);
  T value = 77;
  in >> value;
  in.clear();
  std::string rest;
  std::getline(in, rest);
  std::cout << name << ' ' << +value << ' ' << STATE(in) << " [" << rest << "]\\n";
}
int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    probe<short>(line, "short"); probe<unsigned short>(line, "ushort");
    probe<int>(line, "int"); probe<unsigned>(line, "unsigned");
    probe<long>(line, "long"); probe<unsigned long>(line, "ulong");
    probe<long long>(line, "ll"); probe<unsigned long long>(line, "ull");
    probe<double>(line, "double");
  }
}
`;

const TRICKY_NUMBERS = [
  '42', '-17', '+5', '007', ' \t 12 tail', '32767', '32768', '-32769', '65535', '65536',
  '2147483647', '2147483648', '-2147483648', '-2147483649', '4294967295', '4294967296',
  '9223372036854775807', '9223372036854775808', '-9223372036854775808', '-9223372036854775809',
  '18446744073709551615', '18446744073709551616', '99999999999999999999999', '-1', '-0',
  'abc', '', '-', '+x', '12abc', '3.75', '-.5e3', '1e', '1e+', '.', '1.5e-3x', '1e400', '1e-400', '0x1F', '  ',
];

const READ_FROM_CIN = `#include <bits/stdc++.h>
${STATE}
int main() {
  SYNC
  int a; long long b; unsigned c; double d; std::string s; char ch;
  std::cin >> a >> b >> c >> d >> s >> ch;
  std::cout << a << ' ' << b << ' ' << c << ' ' << d << ' ' << s << ' ' << ch << ' ' << STATE(std::cin) << '\\n';
  int bad = 5;
  std::cin >> bad;
  std::cout << bad << ' ' << STATE(std::cin) << '\\n';
  std::cin.clear();
  std::string word;
  std::cin >> word;
  int last = 9;
  std::cin >> last;
  std::cout << word << ' ' << last << ' ' << STATE(std::cin) << '\\n';
  std::cin >> last;
  std::cout << last << ' ' << STATE(std::cin) << '\\n';
}
`;

const WRITE_EVERY_TYPE = `#include <bits/stdc++.h>
int main() {
  using L = std::numeric_limits<long long>;
  std::cout << short(-32768) << ' ' << (unsigned short)65535 << ' ' << INT_MIN << ' ' << INT_MAX << ' ' << 0u << ' ' << UINT_MAX << '\\n';
  std::cout << LONG_MIN << ' ' << ULONG_MAX << ' ' << L::min() << ' ' << L::max() << ' ' << ULLONG_MAX << ' ' << 0LL << '\\n';
  std::cout << std::hex << 255 << ' ' << std::showbase << 255 << std::dec << std::noshowbase << ' ' << std::showpos << 7 << std::noshowpos << '\\n';
  std::cout << std::setw(6) << 42 << '|' << std::setfill('*') << std::left << std::setw(6) << -42 << '|' << std::setfill(' ') << std::right << '\\n';
  std::cout << 3.14159265358979 << ' ' << 1e20 << ' ' << 1.0 / 3 << ' ' << -0.0 << ' ' << 100.0 << ' ' << 1e-7 << ' ' << 0.1f << '\\n';
  std::cout << std::fixed << std::setprecision(9) << 3.14159265358979 << ' ' << 2.5 << ' ' << -1e10 << ' ' << 1e-12 << '\\n';
  std::cout << std::scientific << std::setprecision(3) << 123456.789 << ' ' << 0.0001234 << '\\n';
  std::cout << std::defaultfloat << std::setprecision(17) << 0.1 << ' ' << std::setprecision(0) << 2.5 << ' ' << std::setprecision(6) << '\\n';
  std::cout << std::showpoint << 2.0 << std::noshowpoint << ' ' << std::uppercase << 1e30 << std::nouppercase << ' ' << std::setw(10) << 1.5 << '\\n';
  std::cout << std::numeric_limits<double>::infinity() << ' ' << -std::numeric_limits<double>::infinity() << ' ' << std::sqrt(-1.0) << '\\n';
  std::cout << 1.25L << ' ' << std::fixed << std::setprecision(4) << 2.0L / 3 << ' ' << std::defaultfloat << 1e-300L << '\\n';
  std::cout << std::hexfloat << 0.5 << std::defaultfloat << ' ' << std::fixed << std::setprecision(200) << 1.0 << std::defaultfloat << '\\n';
  std::ostringstream text;
  text << 12 << ',' << -3LL << ',' << 2.5;
  std::cout << text.str() << '\\n';
}
`;

const INTERLEAVED = `#include <bits/stdc++.h>
int main() {
  int a, b, c;
  std::cin >> a;
  scanf("%d", &b);
  std::cin >> c;
  char line[64];
  scanf(" %63[^\\n]", line);
  std::cout << "cin " << a;
  printf(" printf %d", b);
  std::cout << " cin " << c << std::flush;
  printf(" line [%s]\\n", line);
  std::cout << std::endl;
}
`;

describe('fast stream input and output', () => {
  it('reads every integer type and double exactly as libc++ does, flags and leftovers included', async () => {
    const { fast, plain } = await both(READ_EVERY_TYPE, `${TRICKY_NUMBERS.join('\n')}\n`);
    expect(fast.split('\n').length).toBe(TRICKY_NUMBERS.length * 9 + 1);
    expect(fast).toBe(plain);
  }, 240_000);

  it('reads from cin the same way with and without sync_with_stdio(false), up to the end of input', async () => {
    const input = '-12 123456789012 4000000000 2.5e2 word x  oops 31';
    for (const sync of ['', 'std::ios::sync_with_stdio(false); std::cin.tie(nullptr);']) {
      const { fast, plain } = await both(READ_FROM_CIN.replace('SYNC', sync), input);
      expect(fast).toBe(plain);
      expect(fast).toContain('0 0010\noops 31 0100\n31 0110\n');
    }
  }, 240_000);

  it('writes every integer and floating type exactly as libc++ does, falling back for widths, bases and signs', async () => {
    const { fast, plain } = await both(WRITE_EVERY_TYPE, '');
    expect(fast).toBe(plain);
    expect(fast).toContain('3.141592654 2.500000000');
  }, 240_000);

  it('keeps cin, scanf, cout and printf in step while the streams stay synced with stdio', async () => {
    const { fast, plain } = await both(INTERLEAVED, '1 2\n3 rest of the line\n');
    expect(fast).toBe(plain);
    expect(fast).toBe('cin 1 printf 2 cin 3 line [rest of the line]\n\n');
  }, 240_000);

  it('still prints everything at exit after sync_with_stdio(false), even without a flush', async () => {
    const source = `#include <bits/stdc++.h>
int main() { std::ios::sync_with_stdio(false); std::cin.tie(nullptr); int n; std::cin >> n; for (int i = 0; i < n; i++) std::cout << i << '\\n'; }`;
    const { fast } = await both(source, '100000');
    const lines = fast.trimEnd().split('\n');
    expect(lines).toHaveLength(100_000);
    expect(lines.at(-1)).toBe('99999');
  }, 240_000);

  it('reads and writes many numbers at least five times faster than libc++ alone', async () => {
    const source = `#include <bits/stdc++.h>
int main() { std::ios::sync_with_stdio(false); std::cin.tie(nullptr); int n; std::cin >> n; long long s = 0;
  for (int i = 0; i < n; i++) { int x; std::cin >> x; s += x; std::cout << x << '\\n'; } std::cout << s << '\\n'; }`;
    const count = 100_000;
    const input = `${count}\n${Array.from({ length: count }, (_, i) => (i * 7919) % 2_000_003 - 1_000_000).join(' ')}\n`;
    const [fast, plain] = await Promise.all([build(source, true), build(source, false)]);
    const fastRun = await run(fast, input);
    const plainRun = await run(plain, input);
    expect(fastRun.stdout).toBe(plainRun.stdout);
    expect(plainRun.ms / fastRun.ms).toBeGreaterThan(5);
  }, 240_000);
});
