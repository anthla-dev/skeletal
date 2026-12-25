const ON_CODEFORCES = /^(?:[a-z0-9-]+\.)?codeforces\.com$/;
const LIST_OF_PROBLEMS = /^(\/(?:contest|gym)\/\d+)\/problems$/;

export function problemUrl(address: string, name: string): string | null {
  let url: URL;
  try {
    url = new URL(address);
  } catch {
    return null;
  }
  if (url.protocol !== 'https:' || url.port || !ON_CODEFORCES.test(url.hostname) || !/^\/[\w/-]+$/.test(url.pathname)) return null;
  const [, contest] = LIST_OF_PROBLEMS.exec(url.pathname) ?? [];
  const [, index] = /^([A-Z]\d*)\./.exec(name) ?? [];
  return url.origin + (contest && index ? `${contest}/problem/${index}` : url.pathname);
}

export const submitUrl = (problem: string) => (/\/problem\/[^/]/.test(problem) ? problem.replace('/problem/', '/submit/') : null);
