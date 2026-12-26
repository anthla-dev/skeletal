import { LIMITS } from '../engine/contract';

export { LIMITS };

export const KB = 1024;
export const MB = 1024 * KB;

export const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));
