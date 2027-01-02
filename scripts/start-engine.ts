import { readFileSync } from 'node:fs';
import { initSync } from '../src/engine/page.js';

initSync({ module: new WebAssembly.Module(readFileSync('src/engine/page.wasm')) });
