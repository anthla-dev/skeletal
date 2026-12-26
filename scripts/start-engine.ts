import { readFileSync } from 'node:fs';
import { startEngine } from '../src/engine/start';

startEngine(new WebAssembly.Module(readFileSync('src/engine/engine.wasm')));
