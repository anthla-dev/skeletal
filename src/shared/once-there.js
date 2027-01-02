import { WAITS_MS } from '../engine/constants.js';

export async function fetchOnceThere(fetchFile, url, pause, options) {
  let answer = await fetchFile(url, options);
  for (const ms of WAITS_MS) {
    if (answer.ok) break;
    await pause(ms);
    answer = await fetchFile(url, { ...options, cache: 'reload' });
  }
  return answer;
}

export function loadOnce(load) {
  let loading = null;
  return () => (loading ??= load().catch((error) => {
    loading = null;
    throw error;
  }));
}
