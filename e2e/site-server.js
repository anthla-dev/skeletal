import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, join } from 'node:path';
import { siteHeaders } from './support.js';

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.css': 'text/css',
  '.ttf': 'font/ttf',
  '.wasm': 'application/wasm',
};

const PAGES = { '/': '/index.html', '/docs': '/docs.html' };

export class SiteServer {
  static address = 'http://127.0.0.1:4174';
  changed = new Map();
  missing = new Map();
  pages = 'open';
  #server = createServer((request, response) => void this.#answer(new URL(request.url, SiteServer.address).pathname, response));

  start() {
    const { hostname, port } = new URL(SiteServer.address);
    return new Promise((resolve) => this.#server.listen(Number(port), hostname, resolve));
  }

  async stop() {
    const closed = new Promise((resolve) => this.#server.close(resolve));
    this.#server.closeAllConnections();
    await closed;
  }

  file(path) {
    return readFile(join('dist', path), 'utf8');
  }

  async #answer(path, response) {
    const page = PAGES[path];
    if (page && this.pages === 'silent') return;
    const file = page ?? path;
    const body = page && this.pages === 'failing' ? null : await this.#read(file);
    const status = page && this.pages === 'failing' ? 503 : body === null ? 404 : 200;
    response.writeHead(status, { ...siteHeaders(), 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream', 'Cache-Control': 'no-store' });
    response.end(body ?? 'nothing here');
  }

  async #read(file) {
    const missing = this.missing.get(file) ?? 0;
    if (missing > 0) {
      this.missing.set(file, missing - 1);
      return null;
    }
    return this.changed.has(file) ? this.changed.get(file) : readFile(join('dist', file)).catch(() => null);
  }
}
