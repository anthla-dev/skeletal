export const WAITS_MS: readonly number[] = [500, 1000, 2000, 4000, 8000];

export async function onceThere<T>(ask: (again: boolean) => Promise<T>, isThere: (answer: T) => boolean, pause: (ms: number) => Promise<unknown>): Promise<T> {
  let answer = await ask(false);
  for (const ms of WAITS_MS) {
    if (isThere(answer)) break;
    await pause(ms);
    answer = await ask(true);
  }
  return answer;
}

export const fetchOnceThere = (fetchFile: (url: string, init?: RequestInit) => Promise<Response>, url: string, pause: (ms: number) => Promise<unknown>, init?: RequestInit): Promise<Response> =>
  onceThere((again) => fetchFile(url, again ? { ...init, cache: 'reload' } : init), ({ ok }) => ok, pause);
