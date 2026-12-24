import { Reader, countImports, leb, readSections, replaceSections, skipImmediates, sleb } from './wasm';

export const OVERFLOW_FLAG = '__skeletal_stack_overflow';

function exportedGlobal(wasm: Uint8Array, exportStart: number, name: string): number | null {
  const r = new Reader(wasm, exportStart);
  const count = r.u32();
  const wanted = new TextEncoder().encode(name);
  for (let i = 0; i < count; i++) {
    const length = r.u32();
    const matches = length === wanted.length && wanted.every((b, j) => wasm[r.p + j] === b);
    r.skip(length);
    const kind = r.byte();
    const index = r.u32();
    if (matches && kind === 3) return index;
  }
  return null;
}

function globalValue(wasm: Uint8Array, globalStart: number, index: number): number | null {
  const r = new Reader(wasm, globalStart);
  const count = r.u32();
  for (let i = 0; i < count && i <= index; i++) {
    r.skip(2);
    const op = r.byte();
    if (op !== 0x41) return null;
    const value = r.s32();
    if (r.byte() !== 0x0b) return null;
    if (i === index) return value;
  }
  return null;
}

function instrumentBody(body: Uint8Array, sp: number, check: number[]): { bytes: number[]; inserted: number } {
  const r = new Reader(body);
  const groups = r.u32();
  for (let i = 0; i < groups; i++) { r.skipLeb(); r.skipLeb(); }
  const out = Array.from(body.subarray(0, r.p));
  let inserted = 0;
  while (r.p < body.length) {
    const start = r.p;
    const op = r.byte();
    let isSpWrite = false;
    if (op === 0x24) { const idx = r.u32(); isSpWrite = idx === sp; } else skipImmediates(r, op);
    out.push(...body.subarray(start, r.p));
    if (isSpWrite) { out.push(...check); inserted++; }
  }
  return { bytes: out, inserted };
}

function instrument(wasm: Uint8Array): Uint8Array {
  const sections = readSections(wasm);
  const find = (id: number) => sections.find((s) => s.id === id);
  const globalSec = find(6), exportSec = find(7), codeSec = find(10), importSec = find(2);
  if (!globalSec || !exportSec || !codeSec) throw new Error('missing global, export or code section');

  const { globals: importedGlobals } = countImports(wasm, importSec);
  const gr = new Reader(wasm, globalSec.payloadStart);
  const globalCount = gr.u32();
  if (globalCount < 1 || wasm[gr.p] !== 0x7f || wasm[gr.p + 1] !== 0x01) throw new Error('first global is not a mutable i32');
  const sp = importedGlobals, flag = importedGlobals + globalCount;
  const lowIndex = exportedGlobal(wasm, exportSec.payloadStart, '__stack_low');
  const floor = lowIndex === null || lowIndex < importedGlobals ? 0 : globalValue(wasm, globalSec.payloadStart, lowIndex - importedGlobals) ?? 0;
  const check = [
    0x23, ...leb(sp), 0x41, ...sleb(floor), 0x48,
    0x04, 0x40,
    0x41, 0x01, 0x24, ...leb(flag),
    0x00,
    0x0b,
  ];

  const globalPayload = [...leb(globalCount + 1), ...wasm.subarray(gr.p, globalSec.end), 0x7f, 0x01, 0x41, 0x00, 0x0b];

  const er = new Reader(wasm, exportSec.payloadStart);
  const exportCount = er.u32();
  const name = Array.from(new TextEncoder().encode(OVERFLOW_FLAG));
  const exportPayload = [...leb(exportCount + 1), ...wasm.subarray(er.p, exportSec.end), ...leb(name.length), ...name, 0x03, ...leb(flag)];

  const cr = new Reader(wasm, codeSec.payloadStart);
  const bodies = cr.u32();
  const codePayload: number[] = [...leb(bodies)];
  let inserted = 0;
  for (let i = 0; i < bodies; i++) {
    const size = cr.u32();
    const body = wasm.subarray(cr.p, cr.p + size);
    cr.skip(size);
    const res = instrumentBody(body, sp, check);
    inserted += res.inserted;
    codePayload.push(...leb(res.bytes.length));
    for (const x of res.bytes) codePayload.push(x);
  }
  if (inserted === 0) throw new Error('no stack-pointer writes found');

  return replaceSections(wasm, sections, { 6: globalPayload, 7: exportPayload, 10: codePayload });
}

export function addStackCheck(wasm: Uint8Array): Uint8Array | null {
  try {
    return instrument(wasm);
  } catch {
    return null;
  }
}
