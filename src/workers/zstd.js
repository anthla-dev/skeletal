const BUFFER_WORDS = 3;
const FIRST_ERROR = 0xffffff00;

export function unzstd(decoder) {
  const { exports: zstd } = new WebAssembly.Instance(decoder, { env: { 'emscripten_notify_memory_growth': () => {} } });
  const context = zstd.ZSTD_createDCtx();
  const mostIn = zstd.ZSTD_DStreamInSize();
  const mostOut = zstd.ZSTD_DStreamOutSize();
  const [input, output] = [zstd.malloc(mostIn), zstd.malloc(mostOut)];
  const [inputBuffer, outputBuffer] = [zstd.malloc(BUFFER_WORDS * 4), zstd.malloc(BUFFER_WORDS * 4)];
  const words = (buffer) => new Uint32Array(zstd.memory.buffer, buffer, BUFFER_WORDS);
  let expected = 1;

  function step() {
    words(outputBuffer).set([output, mostOut, 0]);
    expected = zstd.ZSTD_decompressStream(context, outputBuffer, inputBuffer) >>> 0;
    if (expected >= FIRST_ERROR) throw new Error('a downloaded file is damaged');
    return words(outputBuffer)[2];
  }

  return new TransformStream({
    transform(chunk, controller) {
      for (let at = 0; at < chunk.length; at += mostIn) {
        const part = chunk.subarray(at, at + mostIn);
        new Uint8Array(zstd.memory.buffer).set(part, input);
        words(inputBuffer).set([input, part.length, 0]);
        while (words(inputBuffer)[2] < part.length) {
          const written = step();
          if (written) controller.enqueue(new Uint8Array(zstd.memory.buffer, output, written).slice());
        }
      }
    },
    flush() {
      if (expected) throw new Error('a downloaded file is cut short');
    },
  });
}
