import { STACK_BYTES, type Facts, type Log, type Moment, type Place, type Scope, type Share } from './contract';
import { engine, put, replyBytes, replyOf } from './door';

export function protect(program: Uint8Array): Uint8Array | null {
  put(program);
  return replyBytes(engine().protect());
}

export function deepen(program: Uint8Array, stackBytes = STACK_BYTES): Uint8Array | null {
  put(program);
  return replyBytes(engine().deepen(stackBytes));
}

export function locateCrash(linked: Uint8Array, isDeep: boolean, stack: string, fileNames: string[]): Place[] {
  put(linked, stack, fileNames);
  return replyOf<Place[]>(engine().locateCrash(isDeep));
}

export function sample(linked: Uint8Array): Uint8Array | null {
  put(linked);
  return replyBytes(engine().sample());
}

export function hotLines(linked: Uint8Array, isDeep: boolean, moments: Moment[], fileNames: string[]): Share[] {
  put(linked, moments, fileNames);
  return replyOf<Share[]>(engine().hotLines(isDeep));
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
