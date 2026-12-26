import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const TARGET = 'wasm32-unknown-unknown';
const BUILT = join('target', TARGET, 'release', 'engine.wasm');
const USED = join('src', 'engine', 'engine.wasm');

const { error, status } = spawnSync('cargo', ['build', '--quiet', '--release', '--locked', '--package', 'engine', '--target', TARGET], { stdio: 'inherit' });
if (error) throw new Error('Skeletal’s engine is written in Rust. Install Rust from https://rustup.rs, open a new terminal, and run this again.', { cause: error });
if (status !== 0) process.exit(status ?? 1);

const engine = readFileSync(BUILT);
if (!existsSync(USED) || !readFileSync(USED).equals(engine)) writeFileSync(USED, engine);
console.log(`engine ready in ${USED}: ${Math.round(engine.length / 1024)} KB`);
