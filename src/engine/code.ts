import type { Facts, Log, Scope } from './contract';
import { engine, put, replyOf } from './door';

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
