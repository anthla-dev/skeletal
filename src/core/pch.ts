import { hasExceptions } from './toolchain';

const PCH_PATH = 'bits/stdc++.h.pch';

export const headersFor = (std: string, exceptions: boolean) => (exceptions ? `${std} with exceptions` : std);

export function precompiledFor(startsWithStandardHeaders: boolean, args: string[], made: ReadonlySet<string>): string | null {
  const std = args.find((a) => a.startsWith('-std='))?.slice('-std='.length);
  const name = std && headersFor(std, hasExceptions(args));
  return name && made.has(name) && startsWithStandardHeaders ? name : null;
}

export const withPch = (args: string[]) => [...args.slice(0, 2), '-include-pch', PCH_PATH, ...args.slice(2)];
