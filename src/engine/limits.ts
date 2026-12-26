import { engine } from './door';

export const stackMb = (memoryLimitMb: number) => engine().stackMb(memoryLimitMb);

export const maxMemoryBytes = (memoryLimitMb: number) => engine().maxMemoryBytes(memoryLimitMb);

export const killAfterMs = (timeLimitMs: number) => engine().killAfterMs(timeLimitMs);
