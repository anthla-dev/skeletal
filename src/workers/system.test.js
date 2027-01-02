import { readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';
import { openBuilder } from './builder.js';
import { startRunner } from './runner.js';
import { run } from './runner.test-support.js';

const WASI = 'wasi_snapshot_preview1';
const SYSTEM_CALL = 'wasi.';
const MADE_BY_THE_COMPILER = ['__data_end', '__heap_base'];
const HEADER = [0, 0x61, 0x73, 0x6d, 1, 0, 0, 0];
const I32 = 0x7f;
const I64 = 0x7e;
const NOTHING_TO_NOTHING = [0x60, 0, 0];
const EXIT_CODE = 7;

const SYSTEM_CALLS = {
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

const section = (id, items) => {
  const bytes = [items.length, ...items.flat()];
  return [id, (bytes.length & 0x7f) | 0x80, bytes.length >> 7, ...bytes];
};
const text = (name) => [name.length, ...new TextEncoder().encode(name)];

function programThatImports(calls) {
  const types = calls.map(([name, parameters]) => [
    0x60, parameters.length, ...[...parameters].map((kind) => (kind === 'I' ? I64 : I32)), ...(NO_RESULT.includes(name) ? [0] : [1, I32]),
  ]);
  const imports = calls.map(([name], type) => [...text(WASI), ...text(name), 0, type]);
  const exit = calls.findIndex(([name]) => name === 'proc_exit');
  const main = [0, 0x41, EXIT_CODE, 0x10, exit, 0x0b];
  return new Uint8Array([
    ...HEADER,
    ...section(1, [...types, NOTHING_TO_NOTHING]),
    ...section(2, imports),
    ...section(3, [[types.length]]),
    ...section(5, [[0, 1]]),
    ...section(7, [[...text('memory'), 2, 0], [...text('_start'), 0, imports.length]]),
    ...section(10, [[main.length, ...main]]),
  ]);
}

const nameOf = ({ name }) => name;
const usesOfRust = (file) => [...readFileSync(`src/workers/${file}`, 'utf8').matchAll(/\brust\.(\w+)/g)].map(([, name]) => name);

function scriptOf(start, module) {
  const started = vi.spyOn(WebAssembly, 'Instance');
  start(module);
  const [, { script }] = started.mock.calls[0];
  started.mockRestore();
  return Object.keys(script);
}

const MODULES = [['runner', startRunner], ['builder', openBuilder]].map(([name, start]) => {
  const module = new WebAssembly.Module(readFileSync(`src/engine/${name}.wasm`));
  const offered = WebAssembly.Module.exports(module).map(nameOf).filter((offer) => !MADE_BY_THE_COMPILER.includes(offer));
  return { name, start, module, offered };
});

describe.each(MODULES)('the $name', ({ name, start, module, offered }) => {
  it('offers the system calls of WASI preview 1, and otherwise exactly what its script uses', () => {
    const calls = Object.keys(SYSTEM_CALLS).map((call) => `${SYSTEM_CALL}${call}`);
    const used = new Set([...usesOfRust('system.js'), ...usesOfRust(`${name}.js`)]);
    expect(offered.toSorted()).toEqual([...calls, ...used].sort());
  });

  it('asks its script for exactly what the script gives', () => {
    const asked = WebAssembly.Module.imports(module);
    expect(new Set(asked.map((wanted) => wanted.module))).toEqual(new Set(['script']));
    expect(asked.map(nameOf).sort()).toEqual(scriptOf(start, module).sort());
  });
});

describe('a program', () => {
  const [{ offered }] = MODULES;

  it.each(offered.filter((name) => !name.startsWith(SYSTEM_CALL)))('gets the system calls and nothing else, so not %s', async (name) => {
    const { end } = await run(programThatImports([[name, ''], ['proc_exit', 'i']]), '');
    expect(end).toEqual({ trapped: { kind: 'ERROR', message: expect.stringContaining(`"${name}": function import requires a callable`) } });
  });

  it('may make any system call', async () => {
    expect(await run(programThatImports(Object.entries(SYSTEM_CALLS)), '')).toMatchObject({ end: { exited: EXIT_CODE }, memoryBytes: 65536 });
  });

  it('that can’t start says why, and that it took no time', async () => {
    const { end, wallMs, said } = await run(programThatImports([['path_teleport', 'i'], ['proc_exit', 'i']]), '');
    expect(end).toEqual({ trapped: { kind: 'ERROR', message: expect.stringContaining('path_teleport') } });
    expect(wallMs).toBe(0);
    expect(said).toEqual(['finished', { report: expect.anything() }]);
  });

  it('is refused if it is none', async () => {
    await expect(run(new Uint8Array([1, 2, 3]), '')).rejects.toThrow(WebAssembly.CompileError);
  });
});
