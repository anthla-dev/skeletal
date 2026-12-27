import { CLANGD_FOLDER } from '../engine/constants.js';
import { CLANGD_FILES, importFile, tool, unpackBytes } from './assets.js';
import { unbundle } from './bundle.js';
import { frameReader } from './frames.js';

const ARGS = ['--background-index=false', '--log=error', '--pch-storage=memory', '-j=2', '--header-insertion=never', '--clang-tidy=false', '--limit-results=100'];
const FOLDERS_OF_HEADERS = { usr: 'include/', 'usr/gcc': '' };

const inbox = [];
let disk = null;
let wanted = {};
let written = new Map();

function writeIncluded() {
  if (!disk) return;
  const files = new Map(Object.entries(wanted));
  for (const name of written.keys()) if (!files.has(name)) disk.unlink(`${CLANGD_FOLDER}/${name}`);
  for (const [name, text] of files) if (text !== written.get(name)) disk.writeFile(`${CLANGD_FOLDER}/${name}`, text);
  written = files;
}

self.onmessage = ({ data }) => {
  const { files, message } = JSON.parse(data.text);
  if (message) inbox.push(message);
  else {
    wanted = files;
    writeIncluded();
  }
};

async function loadHeaders([name, folder]) {
  const files = unbundle(await unpackBytes(tool(name)));
  return files.filter(([path]) => path.startsWith(folder)).map(([path, contents]) => [`/${name}/${path}`, contents]);
}

function writeAll(fs, files) {
  const made = new Set();
  for (const [path, contents] of files) {
    const folder = path.slice(0, path.lastIndexOf('/'));
    if (!made.has(folder)) fs.mkdirTree(folder);
    made.add(folder);
    fs.writeFile(path, contents);
  }
}

async function start() {
  const [headers, wasm, { default: runClangd }] = await Promise.all([
    Promise.all(Object.entries(FOLDERS_OF_HEADERS).map(loadHeaders)),
    unpackBytes(`${CLANGD_FILES}clangd.wasm`),
    importFile(`${CLANGD_FILES}clangd.mjs`),
  ]);
  const wasmUrl = URL.createObjectURL(new Blob([wasm], { type: 'application/wasm' }));
  await runClangd({
    messageBuf: inbox,
    arguments: ARGS,
    mainScriptUrlOrBlob: `${CLANGD_FILES}clangd.js`,
    locateFile: (path) => (path.endsWith('.wasm') ? wasmUrl : `${CLANGD_FILES}${path}`),
    print: () => {},
    printErr: () => {},
    preRun: [({ FS }) => {
      FS.init(() => null, frameReader((text) => self.postMessage({ text })), () => {});
      writeAll(FS, headers.flat());
      FS.mkdirTree(CLANGD_FOLDER);
      disk = FS;
      writeIncluded();
    }],
  });
  URL.revokeObjectURL(wasmUrl);
}

start().catch((error) => self.postMessage({ text: JSON.stringify({ failed: String(error?.message ?? error) }) }));
