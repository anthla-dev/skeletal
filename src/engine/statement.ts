import type { Statement } from './contract';
import { engine, maybeReplyOf, put } from './door';

export function readStatement(copied: string): Statement | null {
  put(copied);
  return maybeReplyOf<Statement>(engine().readStatement());
}

export function readLink(hash: string): Statement | null {
  put(hash);
  return maybeReplyOf<Statement>(engine().readLink());
}
