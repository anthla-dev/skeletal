declare const SITE: { version: string; files: string[]; tools: string[]; toolsCache: string };

interface Lifecycle extends Event {
  waitUntil: (work: Promise<unknown>) => void;
}

interface Fetching extends Lifecycle {
  request: Request;
  respondWith: (response: Promise<Response>) => void;
}

interface Scope {
  clients: { claim: () => Promise<void> };
  addEventListener: ((type: 'install' | 'activate', listener: (e: Lifecycle) => void) => void) & ((type: 'fetch', listener: (e: Fetching) => void) => void);
}

const sw = self as unknown as Scope;
const SITE_CACHES = 'skeletal-site-';
const SITE_CACHE = SITE_CACHES + SITE.version;
const PAGES = ['/', '/docs'];
const ASSET = /\/assets\/[\w.-]+/g;
const PATIENCE_MS = 3000;

const kept = (path: string) => caches.match(path, { cacheName: SITE_CACHE });

async function keepSite() {
  const cache = await caches.open(SITE_CACHE);
  try {
    await cache.addAll([...PAGES.map((page) => new Request(page, { cache: 'no-cache', redirect: 'error' })), ...SITE.files]);
    for (const page of PAGES) {
      const html = await (await kept(page))?.text();
      if (html?.match(ASSET)?.some((file) => !SITE.files.includes(file))) throw new Error(`${page} belongs to another version of the site`);
    }
  } catch (err) {
    await caches.delete(SITE_CACHE);
    throw err;
  }
}

async function dropOldFiles() {
  for (const name of await caches.keys()) if (name.startsWith(SITE_CACHES) && name !== SITE_CACHE) await caches.delete(name);
  const tools = await caches.open(SITE.toolsCache);
  for (const request of await tools.keys()) if (!SITE.tools.includes(new URL(request.url).pathname)) await tools.delete(request);
}

async function takeOver() {
  await dropOldFiles();
  await sw.clients.claim();
}

async function openPage(request: Request, page: string): Promise<Response> {
  const fresh = fetch(request);
  const answer = await Promise.race([
    fresh.catch(() => null),
    new Promise<null>((resolve) => setTimeout(() => resolve(null), PATIENCE_MS)),
  ]);
  if (answer && answer.status < 500) return answer;
  return (await kept(page)) ?? fresh;
}

const openFile = async (request: Request, path: string) => (await kept(path)) ?? fetch(request);

sw.addEventListener('install', (e) => e.waitUntil(keepSite()));
sw.addEventListener('activate', (e) => e.waitUntil(takeOver()));
sw.addEventListener('fetch', (e) => {
  const { request } = e;
  const { origin, pathname } = new URL(request.url);
  if (request.method !== 'GET' || origin !== location.origin) return;
  if (request.mode === 'navigate') {
    if (PAGES.includes(pathname)) e.respondWith(openPage(request, pathname));
  } else if (SITE.files.includes(pathname)) e.respondWith(openFile(request, pathname));
});
