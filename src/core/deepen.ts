import { Reader, countImports, joinBytes, leb, readCatches, readSections, replaceSections, skipImmediates, sleb } from './wasm';

export const HOPS = 'deep';
export const MAX_HOPS = 1024;

export const entryOf = (hop: string) => `enter ${hop}`;

const STACK_BYTES = 500_000;
const SPARE = 1.2;

const frameBytes = (locals: number) => 192 + 12 * locals;

const I32 = 0x7f;
const F64 = 0x7c;
const NOTHING = 0x40;

interface FunctionType {
  params: number[];
  results: number[];
}

interface Body {
  bytes: Uint8Array;
  locals: number;
  calls: number[];
  landings: Set<number>;
}

interface Elements {
  offset: Uint8Array;
  functions: number[];
}

const list = <T>(r: Reader, item: () => T): T[] => Array.from({ length: r.u32() }, item);

const vector = (items: ArrayLike<number>[]) => joinBytes([leb(items.length), ...items]);

const sized = (bytes: ArrayLike<number>) => joinBytes([leb(bytes.length), bytes]);

const text = (s: string) => sized(new TextEncoder().encode(s));

const isCall = (op: number) => op === 0x10 || op === 0x12;
const isIndirectCall = (op: number) => op === 0x11 || op === 0x13;
const isFunctionReference = (op: number) => op === 0xd2;
const isLoop = (op: number) => op === 0x03;
const isTry = (op: number) => op === 0x1f;
const opensBlock = (op: number) => (op >= 0x02 && op <= 0x04) || isTry(op);
const closesBlock = (op: number) => op === 0x0b;

function readTypes(r: Reader): FunctionType[] {
  const valueType = () => {
    const type = r.byte();
    if (type < 0x69) throw new Error('unsupported value type');
    return type;
  };
  return list(r, () => {
    if (r.byte() !== 0x60) throw new Error('unsupported type');
    return { params: list(r, valueType), results: list(r, valueType) };
  });
}

function readElements(r: Reader): Elements[] {
  return list(r, () => {
    if (r.u32() !== 0) throw new Error('unsupported element segment');
    const start = r.p;
    if (r.byte() !== 0x41) throw new Error('unsupported table offset');
    r.skipLeb();
    if (r.byte() !== 0x0b) throw new Error('unsupported table offset');
    return { offset: r.b.subarray(start, r.p), functions: list(r, () => r.u32()) };
  });
}

function skipLocals(r: Reader): number {
  let locals = 0;
  for (let groups = r.u32(); groups > 0; groups--) {
    locals += r.u32();
    r.skipLeb();
  }
  return locals;
}

function eachInstruction(r: Reader, visit: (op: number, operands: number) => void) {
  while (r.p < r.b.length) {
    const op = r.byte();
    const operands = r.p;
    skipImmediates(r, op);
    visit(op, operands);
  }
}

function readBody(bytes: Uint8Array, params: number, inTable: (type: number) => number[]): Body {
  const r = new Reader(bytes);
  const locals = params + skipLocals(r);
  const calls = new Set<number>();
  const landings = new Set<number>();
  const open: { loops: boolean; catches: boolean }[] = [];
  eachInstruction(r, (op, operands) => {
    const at = new Reader(bytes, operands);
    if (isCall(op)) calls.add(at.u32());
    else if (isIndirectCall(op)) for (const f of inTable(at.u32())) calls.add(f);
    else if (isTry(op)) {
      at.skipLeb();
      for (const label of readCatches(at)) {
        const block = open.at(-1 - label);
        if (!block || block.loops) throw new Error('unsupported catch');
        block.catches = true;
      }
    } else if (closesBlock(op) && open.pop()?.catches) landings.add(r.p);
    if (opensBlock(op)) open.push({ loops: isLoop(op), catches: false });
  });
  return { bytes, locals, calls: [...calls], landings };
}

function rewriteBody({ bytes, locals, landings }: Body, target: (f: number, op: number) => number, used: number): Uint8Array {
  const r = new Reader(bytes);
  const parts: ArrayLike<number>[] = [];
  let copied = 0;
  const replace = (from: number, to: number, by: ArrayLike<number>) => {
    parts.push(bytes.subarray(copied, from), by);
    copied = to;
  };
  const groups = r.u32();
  if (landings.size) replace(0, r.p, leb(groups + 1));
  r.p = 0;
  skipLocals(r);
  if (landings.size) replace(r.p, r.p, [1, I32, 0x23, ...leb(used), 0x21, ...leb(locals)]);
  eachInstruction(r, (op, operands) => {
    if (isCall(op) || isFunctionReference(op)) replace(operands, r.p, leb(target(new Reader(bytes, operands).u32(), op)));
    if (landings.has(r.p)) replace(r.p, r.p, [0x20, ...leb(locals), 0x24, ...leb(used)]);
  });
  return joinBytes([...parts, bytes.subarray(copied)]);
}

function findCycles(calls: number[][]): (number | null)[] {
  const order = new Map<number, number>();
  const low = new Map<number, number>();
  const cycle = new Map<number, number>();
  const sizes: number[] = [];
  const open: number[] = [];
  const lower = (f: number, to: number) => low.set(f, Math.min(low.get(f)!, to));
  const visit = (f: number) => {
    order.set(f, order.size);
    low.set(f, order.get(f)!);
    open.push(f);
    return { f, next: 0 };
  };
  for (let root = 0; root < calls.length; root++) {
    const path = order.has(root) ? [] : [visit(root)];
    for (let top = path.at(-1); top; top = path.at(-1)) {
      const { f } = top;
      const called = calls[f]![top.next++];
      if (called !== undefined) {
        if (!order.has(called)) path.push(visit(called));
        else if (!cycle.has(called)) lower(f, order.get(called)!);
        continue;
      }
      path.pop();
      const caller = path.at(-1);
      if (caller) lower(caller.f, low.get(f)!);
      if (low.get(f) !== order.get(f)) continue;
      const members = open.splice(open.lastIndexOf(f));
      for (const member of members) cycle.set(member, sizes.length);
      sizes.push(members.length);
    }
  }
  return calls.map((called, f) => {
    const id = cycle.get(f)!;
    return sizes[id]! > 1 || called.includes(f) ? id : null;
  });
}

const passesThroughScript = ({ params, results }: FunctionType) => results.length <= 1 && [...params, ...results].every((type) => type >= F64 && type <= I32);

interface Guard {
  type: FunctionType;
  cost: number;
  hop: number;
  original: number;
}

function guardBody({ type, cost, hop, original }: Guard, used: number, limit: number, stackBytes: number): number[] {
  const level = leb(type.params.length);
  const number = (n: number) => [0x41, ...sleb(n)];
  const read = (global: number) => [0x23, ...leb(global)];
  const write = (global: number) => [0x24, ...leb(global)];
  const call = (f: number) => [...type.params.flatMap((_, i) => [0x20, ...leb(i)]), 0x10, ...leb(f)];
  return [
    1, 1, I32,
    ...read(used), ...number(cost), 0x6a, 0x22, ...level, ...write(used),
    0x20, ...level, ...read(limit), 0x4b,
    0x04, type.results[0] ?? NOTHING,
    ...number(0), ...write(used), ...number(stackBytes), ...write(limit),
    ...call(hop),
    ...number(Math.round(stackBytes * SPARE)), ...write(limit),
    0x05,
    ...call(original),
    0x0b,
    0x20, ...level, ...number(cost), 0x6b, ...write(used),
    0x0b,
  ];
}

function rewrite(wasm: Uint8Array, stackBytes: number): Uint8Array | null {
  const sections = readSections(wasm).filter(({ id }) => id !== 0);
  const section = (id: number) => sections.find((s) => s.id === id);
  const reader = (id: number) => {
    const { payloadStart, end } = section(id)!;
    return new Reader(wasm.subarray(0, end), payloadStart);
  };
  const rest = (r: Reader) => r.b.subarray(r.p);

  const types = readTypes(reader(1));
  const { functions: imported, globals: importedGlobals } = countImports(wasm, section(2));
  const f3 = reader(3);
  const typeOf = list(f3, () => f3.u32());
  const elements = section(9) ? readElements(reader(9)) : [];
  const table = new Set(elements.flatMap(({ functions }) => functions).filter((f) => f >= imported).map((f) => f - imported));
  const inTable = (type: number) => [...table].filter((f) => typeOf[f] === type).map((f) => f + imported);

  const c = reader(10);
  let next = 0;
  const bodies = list(c, () => {
    const size = c.u32();
    const bytes = c.b.subarray(c.p, c.p + size);
    c.skip(size);
    return readBody(bytes, types[typeOf[next++]!]!.params.length, inTable);
  });
  const cycles = findCycles(bodies.map(({ calls }) => calls.filter((f) => f >= imported).map((f) => f - imported)));
  const recursive = [...bodies.keys()].filter((f) => cycles[f] !== null && passesThroughScript(types[typeOf[f]!]!));
  if (!recursive.length) return null;

  const added = recursive.length;
  const guards = new Map(recursive.map((f, i) => [f, imported + added + bodies.length + i]));
  const moved = (f: number) => (f < imported ? f : f + added);
  const guarded = (f: number) => guards.get(f - imported) ?? moved(f);
  const hops = recursive.map((_, i) => `hop ${i}`);

  const imports = reader(2);
  const importCount = imports.u32();
  const globals = reader(6);
  const globalCount = globals.u32();
  const used = importedGlobals + globalCount;
  const limit = used + 1;
  const counter = (value: number) => [I32, 1, 0x41, ...sleb(value), 0x0b];
  const exports = reader(7);
  const exported = list(exports, () => {
    const start = exports.p;
    exports.skip(exports.u32());
    const kind = exports.byte();
    const name = exports.b.subarray(start, exports.p);
    const index = exports.u32();
    return joinBytes([name, leb(kind === 0 ? moved(index) : index)]);
  });

  const replacement: Record<number, ArrayLike<number>> = {
    2: joinBytes([leb(importCount + added), rest(imports), ...recursive.map((f, i) => joinBytes([text(HOPS), text(hops[i]!), [0], leb(typeOf[f]!)]))]),
    3: vector([...typeOf, ...recursive.map((f) => typeOf[f]!)].map(leb)),
    6: joinBytes([leb(globalCount + 2), rest(globals), counter(0), counter(stackBytes)]),
    7: vector([...exported, ...recursive.map((f, i) => joinBytes([text(entryOf(hops[i]!)), [0], leb(moved(f + imported))]))]),
    9: vector(elements.map(({ offset, functions }) => joinBytes([[0], offset, vector(functions.map((f) => leb(guarded(f))))]))),
    10: vector([
      ...bodies.map((body, from) => sized(rewriteBody(body, (f, op) => (isFunctionReference(op) || cycles[f - imported] === cycles[from] ? guarded(f) : moved(f)), used))),
      ...recursive.map((f, i) => sized(guardBody({
        type: types[typeOf[f]!]!,
        cost: frameBytes(bodies[f]!.locals),
        hop: imported + i,
        original: moved(f + imported),
      }, used, limit, stackBytes))),
    ]),
  };
  if (section(8)) replacement[8] = leb(moved(reader(8).u32()));
  return replaceSections(wasm, sections, replacement);
}

export function deepen(wasm: Uint8Array, stackBytes = STACK_BYTES): Uint8Array | null {
  try {
    return rewrite(wasm, stackBytes);
  } catch {
    return null;
  }
}
