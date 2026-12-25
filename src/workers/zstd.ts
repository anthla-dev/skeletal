interface Zstd {
  memory: WebAssembly.Memory;
  malloc: (bytes: number) => number;
  ZSTD_createDCtx: () => number;
  ZSTD_DStreamInSize: () => number;
  ZSTD_DStreamOutSize: () => number;
  ZSTD_decompressStream: (context: number, output: number, input: number) => number;
}

const BUFFER_WORDS = 3;
const FIRST_ERROR = 0xffffff00;

let compiled: WebAssembly.Module | null = null;

function newDecoder(base64: string): Zstd {
  compiled ??= new WebAssembly.Module(Uint8Array.from(atob(base64), (char) => char.charCodeAt(0)));
  return new WebAssembly.Instance(compiled, { env: { emscripten_notify_memory_growth: () => {} } }).exports as unknown as Zstd;
}

export function unzstd(decoder: string): TransformStream<Uint8Array, Uint8Array> {
  const zstd = newDecoder(decoder);
  const context = zstd.ZSTD_createDCtx();
  const mostIn = zstd.ZSTD_DStreamInSize();
  const mostOut = zstd.ZSTD_DStreamOutSize();
  const [input, output] = [zstd.malloc(mostIn), zstd.malloc(mostOut)];
  const [inputBuffer, outputBuffer] = [zstd.malloc(BUFFER_WORDS * 4), zstd.malloc(BUFFER_WORDS * 4)];
  const words = (buffer: number) => new Uint32Array(zstd.memory.buffer, buffer, BUFFER_WORDS);
  let expected = 1;

  function step(): number {
    words(outputBuffer).set([output, mostOut, 0]);
    expected = zstd.ZSTD_decompressStream(context, outputBuffer, inputBuffer) >>> 0;
    if (expected >= FIRST_ERROR) throw new Error('a downloaded file is damaged');
    return words(outputBuffer)[2] ?? 0;
  }

  return new TransformStream({
    transform(chunk, controller) {
      for (let at = 0; at < chunk.length; at += mostIn) {
        const part = chunk.subarray(at, at + mostIn);
        new Uint8Array(zstd.memory.buffer).set(part, input);
        words(inputBuffer).set([input, part.length, 0]);
        while ((words(inputBuffer)[2] ?? 0) < part.length) {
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
