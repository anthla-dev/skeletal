const HOLDS_AN_EXCEPTION = new Uint8Array([
  0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
  1, 4, 1, 0x60, 0, 0,
  3, 2, 1, 0,
  10, 6, 1, 4, 1, 1, 0x69, 0x0b,
]);

export const runsExceptions = () => WebAssembly.validate(HOLDS_AN_EXCEPTION);
