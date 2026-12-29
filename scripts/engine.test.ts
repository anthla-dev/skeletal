import { readFileSync } from 'node:fs';
import { parseSync } from 'oxc-parser';
import { describe, expect, it } from 'vitest';
import { sharedMemory } from '../src/engine/shared';
import { terminalHosts } from '../src/engine/shell';

const DOOR = 'src/engine/door.ts';
const OF_THE_COMPILER = ['__data_end', '__heap_base'];

const module = new WebAssembly.Module(readFileSync('src/engine/engine.wasm'));

function membersOfTheDoor(): string[] {
  const { program } = parseSync(DOOR, readFileSync(DOOR, 'utf8'));
  const declared = program.body.find((node) => node.type === 'TSInterfaceDeclaration' && node.id.name === 'Engine');
  if (declared?.type !== 'TSInterfaceDeclaration') throw new Error(`${DOOR} declares no Engine`);
  return declared.body.body.flatMap((member) => (member.type === 'TSPropertySignature' && member.key.type === 'Identifier' ? [member.key.name] : []));
}

describe('the engine', () => {
  it('offers exactly what the door in TypeScript declares', () => {
    const offered = WebAssembly.Module.exports(module).map(({ name }) => name).filter((name) => !OF_THE_COMPILER.includes(name));
    expect(offered.sort()).toEqual(membersOfTheDoor().sort());
  });

  it('asks the page for exactly what the page gives', () => {
    const wanted = WebAssembly.Module.imports(module).map(({ module: from, name }) => `${from}.${name}`);
    const given = ['failed', 'steadyClockMs', ...Object.keys(sharedMemory), ...Object.keys(terminalHosts)];
    expect(wanted.sort()).toEqual(given.map((name) => `script.${name}`).sort());
  });
});
