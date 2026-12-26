import type { Plugin } from 'vite';

export function preloadEngine(): Plugin {
  return {
    name: 'preload-engine',
    apply: 'build',
    transformIndexHtml: {
      order: 'post',
      handler(_, { filename, bundle }) {
        if (!filename.endsWith('index.html')) return [];
        const engine = Object.keys(bundle ?? {}).find((name) => /^assets\/engine-.*\.wasm$/.test(name));
        if (!engine) throw new Error('the engine is missing from the build');
        return [{ tag: 'link', attrs: { rel: 'preload', as: 'fetch', type: 'application/wasm', href: `/${engine}`, crossorigin: '' }, injectTo: 'head' }];
      },
    },
  };
}
