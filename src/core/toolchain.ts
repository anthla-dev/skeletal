import EXCEPTION_FLAGS from '../../cpp/exceptions.flags.json';
import { maxMemoryBytes, stackMb } from '../engine/limits';
import { SOURCE } from './files';
import { MB } from './limits';
import { standardLabel, type Standard } from './problem';

export const CLANG = `Clang ${__CLANG_VERSION__.split('.')[0]}`;

export const languageName = (std: Standard) => `${standardLabel(std)} (${CLANG}, in your browser)`;

export const PROGRAM = 'main.wasm';

export const RUNTIME = 'fast-io.o';

const STREAMS = '_ZNSt3__213basic_';
const READ = `${STREAMS}istreamIcNS_11char_traitsIcEEErsER`;
const WRITE = `${STREAMS}ostreamIcNS_11char_traitsIcEEEls`;

export const FAST_IO_SYMBOLS = [
  ...['s', 't', 'i', 'j', 'l', 'm', 'x', 'y', 'd'].map((type) => `${READ}${type}`),
  ...['s', 't', 'i', 'j', 'l', 'm', 'x', 'y', 'f', 'd', 'e'].map((type) => `${WRITE}E${type}`),
  '_ZNSt3__28ios_base15sync_with_stdioEb',
];

const RUNTIME_LINK_FLAGS = [RUNTIME, ...FAST_IO_SYMBOLS.map((symbol) => `-Wl,--wrap=${symbol}`)];

const NO_EXCEPTIONS = '-fno-exceptions';

export const LIBRARIES = 'lib';

const EXCEPTION_LINK_FLAGS = [
  `${LIBRARIES}/exceptions.o`, '-Wl,--wrap=__main_void', '-lunwind',
  '-Wl,-mllvm,-exception-model=wasm', '-Wl,-mllvm,-wasm-enable-eh', '-Wl,-mllvm,-wasm-use-legacy-eh=false',
];

const HEADER_FLAGS = [NO_EXCEPTIONS, '-I.'];

const LIBRARY_FLAGS = [...HEADER_FLAGS, `-L${LIBRARIES}`, '-lc-printscan-long-double'];

const WARNING_FLAGS = ['-Wall', '-Wextra', '-Wno-vla-cxx-extension', '-DONLINE_JUDGE'];

const LINE_FLAGS = ['-gdwarf-4', '-gline-tables-only'];

const memoryFlags = (memoryMb: number) => [
  `-Wl,-z,stack-size=${stackMb(memoryMb) * MB}`,
  `-Wl,--max-memory=${maxMemoryBytes(memoryMb)}`,
];

export const clangArgs = (memoryMb: number, std: Standard, file = SOURCE) => [
  'clang++', file, '-o', PROGRAM, `-std=${std}`,
  '-O2', '-flto=thin', ...LINE_FLAGS, ...WARNING_FLAGS, ...LIBRARY_FLAGS,
  ...RUNTIME_LINK_FLAGS, ...memoryFlags(memoryMb),
];

export const withExceptions = (args: string[]) => [
  ...args.flatMap((arg) => (arg === NO_EXCEPTIONS ? EXCEPTION_FLAGS : [arg])),
  ...(args.includes(RUNTIME) ? EXCEPTION_LINK_FLAGS : []),
];

export const hasExceptions = (args: string[]) => !args.includes(NO_EXCEPTIONS);

export const GCC_HEADERS = 'gcc';

export const withGccHeaders = (args: string[]) => [...args, '-isystem', GCC_HEADERS];

export const quickBuild = (args: string[]) => [...args, '-Xclang', '-disable-llvm-passes'];

export const clangdArgs = (std: Standard, file: string, dir: string) => [
  'clang++', '--target=wasm32-wasip1', `-std=${std}`, '-O2', ...WARNING_FLAGS, ...EXCEPTION_FLAGS, `-I${dir}`,
  '-nostdinc', '-isystem', `${dir}/${GCC_HEADERS}`, '-isystem', '/usr/include/c++/v1', '-isystem', '/usr/include', '-isystem', '/usr/include/wasm32-wasip1', '-c', file,
];

export const checkArgs = (std: Standard) => ['clang++', SOURCE, '-fsyntax-only', `-std=${std}`, '-O2', ...WARNING_FLAGS, ...HEADER_FLAGS];
