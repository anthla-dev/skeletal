export class Reader {
  constructor(readonly b: Uint8Array, public p = 0) {}
  byte(): number {
    const b = this.b[this.p++];
    if (b === undefined) throw new Error('unexpected end of module');
    return b;
  }
  u32(): number {
    let result = 0, shift = 0, x: number;
    do { x = this.byte(); result += (x & 0x7f) * 2 ** shift; shift += 7; } while (x & 0x80);
    return result;
  }
  s32(): number {
    let result = 0, shift = 0, x: number;
    do { x = this.byte(); result |= (x & 0x7f) << shift; shift += 7; } while (x & 0x80);
    return shift < 32 && (x & 0x40) ? result | (-1 << shift) : result;
  }
  skipLeb(): void { while (this.byte() & 0x80); }
  skip(n: number): void { this.p += n; if (this.p > this.b.length) throw new Error('unexpected end of module'); }
}

export function leb(n: number): number[] {
  const out: number[] = [];
  do {
    let x = n % 128;
    n = Math.floor(n / 128);
    if (n > 0) x |= 0x80;
    out.push(x);
  } while (n > 0);
  return out;
}

export function sleb(n: number): number[] {
  const out: number[] = [];
  for (;;) {
    const x = n & 0x7f;
    n >>= 7;
    if ((n === 0 && !(x & 0x40)) || (n === -1 && x & 0x40)) {
      out.push(x);
      return out;
    }
    out.push(x | 0x80);
  }
}

function skipMemarg(r: Reader): void {
  const align = r.u32();
  if (align & 0x40) r.skipLeb();
  r.skipLeb();
}

export function readCatches(r: Reader): number[] {
  return Array.from({ length: r.u32() }, () => {
    const everything = r.byte() >= 0x02;
    if (!everything) r.skipLeb();
    return r.u32();
  });
}

export function skipImmediates(r: Reader, op: number): void {
  if (op <= 0x01 || op === 0x05 || op === 0x0a || op === 0x0b || op === 0x0f || op === 0x1a || op === 0x1b) return;
  if (op >= 0x02 && op <= 0x04) return r.skipLeb();
  if (op === 0x08 || op === 0x0c || op === 0x0d || op === 0x10 || op === 0x12 || op === 0xd2) return r.skipLeb();
  if (op === 0x0e) { const n = r.u32(); for (let i = 0; i <= n; i++) r.skipLeb(); return; }
  if (op === 0x11 || op === 0x13) { r.skipLeb(); r.skipLeb(); return; }
  if (op === 0x1c) { const n = r.u32(); r.skip(n); return; }
  if (op === 0x1f) { r.skipLeb(); readCatches(r); return; }
  if (op >= 0x20 && op <= 0x26) return r.skipLeb();
  if (op >= 0x28 && op <= 0x3e) return skipMemarg(r);
  if (op === 0x3f || op === 0x40) return r.skipLeb();
  if (op === 0x41 || op === 0x42) return r.skipLeb();
  if (op === 0x43) return r.skip(4);
  if (op === 0x44) return r.skip(8);
  if (op >= 0x45 && op <= 0xc4) return;
  if (op === 0xd0) return r.skipLeb();
  if (op === 0xd1) return;
  if (op === 0xfc) {
    const sub = r.u32();
    if (sub <= 7) return;
    if (sub === 8 || sub === 10 || sub === 12 || sub === 14) { r.skipLeb(); r.skipLeb(); return; }
    if (sub === 9 || sub === 11 || sub === 13 || (sub >= 15 && sub <= 17)) return r.skipLeb();
  }
  throw new Error(`unsupported opcode 0x${op.toString(16)}`);
}

interface Section { id: number; start: number; end: number; payloadStart: number }

export function readSections(wasm: Uint8Array): Section[] {
  if (wasm.length < 8 || wasm[0] !== 0 || wasm[1] !== 0x61 || wasm[2] !== 0x73 || wasm[3] !== 0x6d) throw new Error('not a wasm module');
  const r = new Reader(wasm, 8);
  const sections: Section[] = [];
  while (r.p < wasm.length) {
    const start = r.p, id = r.byte(), size = r.u32(), payloadStart = r.p;
    r.skip(size);
    sections.push({ id, start, end: r.p, payloadStart });
  }
  return sections;
}

export function countImports(wasm: Uint8Array, section: Section | undefined): { functions: number; globals: number } {
  const counts = { functions: 0, globals: 0 };
  if (!section) return counts;
  const r = new Reader(wasm, section.payloadStart);
  const n = r.u32();
  for (let i = 0; i < n; i++) {
    r.skip(r.u32()); r.skip(r.u32());
    const kind = r.byte();
    if (kind === 0) { r.skipLeb(); counts.functions++; }
    else if (kind === 1) { r.byte(); const f = r.u32(); r.skipLeb(); if (f & 1) r.skipLeb(); }
    else if (kind === 2) { const f = r.u32(); r.skipLeb(); if (f & 1) r.skipLeb(); }
    else if (kind === 3) { r.byte(); r.byte(); counts.globals++; }
    else throw new Error(`unknown import kind ${kind}`);
  }
  return counts;
}

export function joinBytes(parts: ArrayLike<number>[]): Uint8Array {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let o = 0;
  for (const p of parts) { out.set(p, o); o += p.length; }
  return out;
}

export function replaceSections(wasm: Uint8Array, sections: Section[], replacement: Record<number, ArrayLike<number>>): Uint8Array {
  const parts: ArrayLike<number>[] = [wasm.subarray(0, 8)];
  for (const s of sections) {
    const payload = replacement[s.id];
    if (payload) parts.push([s.id, ...leb(payload.length)], payload);
    else parts.push(wasm.subarray(s.start, s.end));
  }
  const out = joinBytes(parts);
  if (!WebAssembly.validate(out as BufferSource)) throw new Error('the changed module does not validate');
  return out;
}
