export function lastBytes(max: number) {
  let ring = new Uint8Array(0);
  let at = 0;
  let full = false;
  return {
    push(bytes: Uint8Array) {
      if (!ring.length) ring = new Uint8Array(max);
      const kept = bytes.length > max ? bytes.subarray(-max) : bytes;
      const room = max - at;
      if (kept.length < room) {
        ring.set(kept, at);
        at += kept.length;
        return;
      }
      ring.set(kept.subarray(0, room), at);
      ring.set(kept.subarray(room));
      at = kept.length - room;
      full = true;
    },

    read(): Uint8Array {
      if (!full) return ring.slice(0, at);
      const out = new Uint8Array(max);
      out.set(ring.subarray(at));
      out.set(ring.subarray(0, at), max - at);
      return out;
    },
  };
}
