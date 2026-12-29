export const WAITS_MS = [500, 1000, 2000, 4000, 8000];

export async function onceThere(ask, isThere, pause) {
  let answer = await ask(false);
  for (const ms of WAITS_MS) {
    if (isThere(answer)) break;
    await pause(ms);
    answer = await ask(true);
  }
  return answer;
}

export const fetchOnceThere = (fetchFile, url, pause, options) =>
  onceThere((again) => fetchFile(url, again ? { ...options, cache: 'reload' } : options), ({ ok }) => ok, pause);

export function loadOnce(load) {
  let loading = null;
  return () => (loading ??= load().catch((error) => {
    loading = null;
    throw error;
  }));
}
