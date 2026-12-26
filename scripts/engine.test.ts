import { readFileSync } from 'node:fs';
import { parseSync } from 'oxc-parser';
import { describe, expect, it } from 'vitest';
import { programMemory, systemCalls } from '../src/engine/program';
import { sharedMemory } from '../src/engine/shared';
import { terminalHosts } from '../src/engine/shell';

const DOOR = 'src/engine/door.ts';
const OF_THE_COMPILER = ['__data_end', '__heap_base'];

const module = new WebAssembly.Module(readFileSync('src/engine/engine.wasm'));

const I32 = 0x7f;
const I64 = 0x7e;

const SYSTEM_CALLS: Record<string, string> = {
  args_get: 'ii', args_sizes_get: 'ii', environ_get: 'ii', environ_sizes_get: 'ii', clock_res_get: 'ii', clock_time_get: 'iIi',
  fd_advise: 'iIIi', fd_allocate: 'iII', fd_close: 'i', fd_datasync: 'i', fd_fdstat_get: 'ii', fd_fdstat_set_flags: 'ii',
  fd_fdstat_set_rights: 'iII', fd_filestat_get: 'ii', fd_filestat_set_size: 'iI', fd_filestat_set_times: 'iIIi', fd_pread: 'iiiIi',
  fd_prestat_get: 'ii', fd_prestat_dir_name: 'iii', fd_pwrite: 'iiiIi', fd_read: 'iiii', fd_readdir: 'iiiIi', fd_renumber: 'ii',
  fd_seek: 'iIii', fd_sync: 'i', fd_tell: 'ii', fd_write: 'iiii', path_create_directory: 'iii', path_filestat_get: 'iiiii',
  path_filestat_set_times: 'iiiiIIi', path_link: 'iiiiiii', path_open: 'iiiiiIIii', path_readlink: 'iiiiii', path_remove_directory: 'iii',
  path_rename: 'iiiiii', path_symlink: 'iiiii', path_unlink_file: 'iii', poll_oneoff: 'iiii', proc_exit: 'i', proc_raise: 'i',
  sched_yield: '', random_get: 'ii', sock_accept: 'iii', sock_recv: 'iiiiii', sock_send: 'iiiii', sock_shutdown: 'ii',
};

const NO_RESULT = ['proc_exit'];

const short = (bytes: number[]) => [(bytes.length & 0x7f) | 0x80, bytes.length >> 7, ...bytes];
const text = (name: string) => [name.length, ...new TextEncoder().encode(name)];

function programThatCallsEverything() {
  const calls = Object.entries(SYSTEM_CALLS);
  const types = calls.map(([name, parameters]) => [
    0x60, parameters.length, ...[...parameters].map((kind) => (kind === 'I' ? I64 : I32)), ...(NO_RESULT.includes(name) ? [0] : [1, I32]),
  ]);
  const imports = calls.map(([name], i) => [...text('wasi'), ...text(name), 0, i]);
  return new Uint8Array([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
    1, ...short([types.length, ...types.flat()]),
    2, ...short([imports.length, ...imports.flat()]),
  ]);
}

function membersOfTheDoor(): string[] {
  const { program } = parseSync(DOOR, readFileSync(DOOR, 'utf8'));
  const declared = program.body.find((node) => node.type === 'TSInterfaceDeclaration' && node.id.name === 'Engine');
  if (declared?.type !== 'TSInterfaceDeclaration') throw new Error(`${DOOR} declares no Engine`);
  return declared.body.body.flatMap((member) => (member.type === 'TSPropertySignature' && member.key.type === 'Identifier' ? [member.key.name] : []));
}

describe('the engine', () => {
  it('offers exactly what the door in TypeScript declares', () => {
    const offered = WebAssembly.Module.exports(module).map(({ name }) => name).filter((name) => !name.startsWith('wasi.') && !OF_THE_COMPILER.includes(name));
    expect(offered.sort()).toEqual(membersOfTheDoor().sort());
  });

  it('asks the page for exactly what the page gives', () => {
    const wanted = WebAssembly.Module.imports(module).map(({ module: from, name }) => `${from}.${name}`);
    const given = ['failed', ...Object.keys(programMemory), ...Object.keys(sharedMemory), ...Object.keys(terminalHosts)];
    expect(wanted.sort()).toEqual(given.map((name) => `page.${name}`).sort());
  });

  it('links to a program that makes any system call of WASI preview 1', () => {
    const calls = systemCalls();
    expect(Object.keys(calls).sort()).toEqual(Object.keys(SYSTEM_CALLS).sort());
    expect(() => new WebAssembly.Instance(new WebAssembly.Module(programThatCallsEverything()), { wasi: calls })).not.toThrow();
  });
});
