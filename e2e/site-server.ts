import { readFile } from 'node:fs/promises';
import { createServer, type ServerResponse } from 'node:http';
import { extname, join } from 'node:path';
import { siteHeaders } from '../scripts/site-headers';

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.css': 'text/css',
  '.ttf': 'font/ttf',
  '.wasm': 'application/wasm',
};

const PAGES: Record<string, string> = { '/': '/index.html', '/docs': '/docs.html' };

export class SiteServer {
  static readonly address = 'http://127.0.0.1:4174';
  readonly changed = new Map<string, string | null>();
  readonly missing = new Map<string, number>();
  pages: 'open' | 'failing' | 'silent' = 'open';
  private readonly server = createServer((request, response) => void this.answer(new URL(request.url ?? '/', SiteServer.address).pathname, response));

  start() {
    const { hostname, port } = new URL(SiteServer.address);
    return new Promise<void>((resolve) => this.server.listen(Number(port), hostname, resolve));
  }

  async stop() {
    const closed = new Promise((resolve) => this.server.close(resolve));
    this.server.closeAllConnections();
    await closed;
  }

  file(path: string) {
    return readFile(join('dist', path), 'utf8');
  }

  private async answer(path: string, response: ServerResponse) {
    const page = PAGES[path];
    if (page && this.pages === 'silent') return;
    const file = page ?? path;
    const body = page && this.pages === 'failing' ? null : await this.read(file);
    const status = page && this.pages === 'failing' ? 503 : body === null ? 404 : 200;
    response.writeHead(status, { ...siteHeaders(), 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream', 'Cache-Control': 'no-store' });
    response.end(body ?? 'nothing here');
  }

  private async read(file: string): Promise<string | Buffer | null> {
    const missing = this.missing.get(file) ?? 0;
    if (missing > 0) {
      this.missing.set(file, missing - 1);
      return null;
    }
    const changed = this.changed.get(file);
    if (changed !== undefined) return changed;
    try {
      return await readFile(join('dist', file));
    } catch {
      return null;
    }
  }
}
