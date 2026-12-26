import { open, textAt } from './door';
import { programMemory } from './program';
import { sharedMemory } from './shared';
import { terminalHosts } from './shell';

const failed = (at: number, length: number) => {
  throw new Error(`the engine failed: ${textAt(at, length)}`);
};

export const startEngine = (module: WebAssembly.Module) => open(module, { failed, ...programMemory, ...sharedMemory, ...terminalHosts });
