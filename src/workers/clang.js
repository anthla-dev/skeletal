export const MAIN = 'clang.wasm';
export const DATA = 'clang-data.wasm';
export const REST = 'clang-rest.wasm';

export function startClang({ main, data, takeRest }, imports) {
  const attach = () => {
    new WebAssembly.Instance(takeRest(), { ...imports, main: program });
  };
  const { exports: program } = new WebAssembly.Instance(main, { ...imports, rest: { attach } });
  new WebAssembly.Instance(data, { main: program });
  return program;
}
