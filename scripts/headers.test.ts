import { existsSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { GCC } from '../src/engine/contract';
import { compileUrl } from '../src/services/explorer';
import { siteHeaders } from './site-headers';

const EXPLORER = new URL(compileUrl(GCC.id)).origin;

const headers = siteHeaders();

const policy = Object.fromEntries(
  (headers['Content-Security-Policy'] ?? '').split(';').map((directive) => directive.trim().split(/\s+/)).map(([name, ...sources]) => [name, sources]),
);

describe('the security headers', () => {
  it('keep the page cross-origin isolated, so no other site’s window or resource shares its process', () => {
    expect(headers['Cross-Origin-Opener-Policy']).toBe('same-origin');
    expect(headers['Cross-Origin-Embedder-Policy']).toBe('require-corp');
    expect(headers['Cross-Origin-Resource-Policy']).toBe('same-origin');
  });

  it('allow only what the page uses: its own files, inline styles for Monaco, clangd’s blob and Compiler Explorer', () => {
    expect(EXPLORER).toBe('https://godbolt.org');
    expect(policy).toEqual({
      'default-src': ["'none'"],
      'script-src': ["'self'", "'wasm-unsafe-eval'"],
      'style-src': ["'self'", "'unsafe-inline'"],
      'img-src': ["'self'", 'data:'],
      'font-src': ["'self'"],
      'connect-src': ["'self'", 'blob:', EXPLORER],
      'worker-src': ["'self'"],
      'base-uri': ["'none'"],
      'form-action': ["'none'"],
      'frame-ancestors': ["'none'"],
    });
  });

  it('stop type sniffing, referrers and device access', () => {
    expect(headers['X-Content-Type-Options']).toBe('nosniff');
    expect(headers['Referrer-Policy']).toBe('no-referrer');
    expect(headers['Permissions-Policy']).toBe('camera=(), microphone=(), geolocation=(), payment=(), usb=(), serial=(), hid=()');
  });
});

it('has a 404 page, without which Cloudflare answers a missing compiler file with index.html and caches it for a year', () => {
  expect(existsSync('public/404.html')).toBe(true);
});
