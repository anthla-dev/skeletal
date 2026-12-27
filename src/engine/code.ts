import { STACK_BYTES, type Facts, type Log, type Place, type Scope } from './contract';
import { engine, put, replyBytes, replyOf } from './door';

export function checkStack(program: Uint8Array): Uint8Array | null {
  put(program);
  return replyBytes(engine().checkStack());
}

export function deepen(program: Uint8Array, stackBytes = STACK_BYTES): Uint8Array | null {
  put(program);
  return replyBytes(engine().deepen(stackBytes));
}

export function locateCrash(linked: Uint8Array, isDeep: boolean, stack: string, fileNames: string[]): Place[] {
  put(linked, stack, fileNames);
  return replyOf<Place[]>(engine().locateCrash(isDeep));
}

export function factsOf(source: string): Facts {
  put(source);
  return replyOf<Facts>(engine().facts());
}

export function scopesAt(source: string, offset: number): Scope[] {
  put(source.slice(0, offset));
  return replyOf<Scope[]>(engine().scopes());
}

export function readLog(log: string, fileNames: string[]): Log {
  put(log, fileNames);
  return replyOf<Log>(engine().readLog());
}
