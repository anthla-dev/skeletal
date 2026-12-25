import type { Standard } from '../src/core/problem';
import type { Verdict } from '../src/core/verdicts';

interface Difference {
  verdict: Verdict;
  why: string;
}

interface Case {
  input: string;
  differs?: Difference;
}

interface Program {
  name: string;
  std: Standard;
  cases: Case[];
}

const plain = (name: string, ...inputs: string[]): Program => ({ name, std: 'c++23', cases: (inputs.length ? inputs : ['']).map((input) => ({ input })) });

const older = (program: Program): Program => ({ ...program, std: 'c++20' });

const differs = (name: string, verdict: Verdict, why: string): Program => ({ name, std: 'c++23', cases: [{ input: '', differs: { verdict, why } }] });

export const CORPUS: Program[] = [
  plain('streams', '3\n1 -2 3000000000\nword  and the rest \n\n1.5a 2b 1e3c', '0\nx\nlast line\n7;'),
  plain('stdio', '5 -9000000000 2.5 text c\n-255 1 1e10 longer-than-ten x\n7 8', '0 0 0 0 0'),
  older(plain('stdio', '2147483647 9223372036854775807 0.000012345 s s')),
  plain('mixed-io', '1 2\n3\nthe rest of it\n'),
  plain('fread', '5\n1 -2 3 9000000000 -5\n'),
  plain('formatting'),
  older(plain('formatting')),
  plain('strings'),
  plain('numbers', [
    '42', '-17', '+5', '007', ' \t 12 tail', '32767', '32768', '-32769', '65535', '65536', '2147483647', '2147483648', '-2147483648', '-2147483649',
    '4294967295', '4294967296', '9223372036854775807', '9223372036854775808', '-9223372036854775808', '-9223372036854775809',
    '18446744073709551615', '18446744073709551616', '99999999999999999999999', '-1', '-0', 'abc', '', '-', '+x', '12abc', '3.75', '-.5e3', '1e', '1e+', '.', '..5',
    '1.5e-3x', '1e400', '-1e400', '1e-400', '1e-310', '0x1F', '  ', '1.5a', '2x', '3km', '1e5e5', '1.2.3', '+-1', '5-3', 'inf', 'nan', '0.1f', '00.50', '1E3',
  ].join('\n')),
  plain('containers'),
  plain('algorithms'),
  plain('older-library'),
  plain('ranges'),
  plain('print'),
  plain('builtins'),
  plain('lg'),
  plain('int128'),
  plain('find-first'),
  plain('order-statistics'),
  older(plain('order-statistics')),
  plain('pb-ds-hash'),
  plain('pb-ds-heaps'),
  plain('pb-ds-trie'),
  plain('pb-ds-exceptions'),
  plain('mt19937'),
  plain('unordered'),
  plain('language', '6'),
  plain('long-double'),
  plain('nan'),
  plain('fft'),
  plain('segment-tree'),
  plain('text', 'the quick brown fox\n\njumps over the lazy dog\r\nthe end'),
  plain('charconv'),
  plain('pragmas'),
  plain('ends', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11'),
  { name: 'null-read', std: 'c++23', cases: [{ input: '0' }, { input: '1', differs: { verdict: 'RAN', why: 'address 0 is ordinary memory in WebAssembly, so using a null pointer goes unnoticed' } }] },
  plain('dfs', '1000', '5000', '100000', '1000000'),
  older(plain('dfs', '5000', '1000000')),
  plain('bridges', '5000', '1000000'),
  plain('function-dfs', '5000', '1000000'),
  plain('big-frames', '1000', '20000'),
  plain('endless-recursion', '-1', '5'),
  plain('exceptions'),
  older(plain('exceptions')),
  plain('exceptions-library', '1 2 3\n4 word'),
  older(plain('exceptions-library', '10 20')),
  plain('exceptions-end', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '10'),
  older(plain('exceptions-end', '11', '12', '13', '14', '15', '16', '17', '18', '19', '20')),
  plain('exceptions-deep', '1000', '20000', '1000000'),
  differs('ranges-new', 'CE', 'libc++ has no views::enumerate or views::chunk yet'),
  differs('distribution', 'WA', 'the standard doesn’t say how a distribution uses the random numbers, so each library draws its own'),
  differs('shuffle', 'WA', 'the standard doesn’t say how shuffle uses the random numbers'),
  differs('rand', 'WA', 'every C library has its own rand(), the one on Codeforces included'),
  differs('hash-order', 'WA', 'the order of an unordered container is up to the library'),
  differs('unstable-sort', 'WA', 'sort may leave equal elements in any order'),
  differs('size-product', 'WA', 'size_t has 32 bits in WebAssembly'),
  differs('long-double-digits', 'WA', 'long double has 113 bits of precision here and 64 with GCC'),
  differs('exception-texts', 'WA', 'the standard doesn’t say what a library’s exception says about itself'),
  differs('terminate-handler', 'WA', 'WebAssembly runs the destructors before it is known that nothing catches an exception'),
  differs('avx2', 'CE', 'WebAssembly has no AVX instructions'),
];
