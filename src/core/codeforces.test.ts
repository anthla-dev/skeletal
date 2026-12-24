import { describe, expect, it } from 'vitest';
import { problemUrl, submitUrl } from './codeforces';

const ON = 'https://codeforces.com';

describe('addresses on Codeforces', () => {
  it('lead from a problem to the page that submits it', () => {
    for (const [problem, submit] of [
      ['/contest/4/problem/A', '/contest/4/submit/A'],
      ['/problemset/problem/1899/B1', '/problemset/submit/1899/B1'],
      ['/gym/102412/problem/K', '/gym/102412/submit/K'],
      ['/group/Kr2bWx/contest/99/problem/C', '/group/Kr2bWx/contest/99/submit/C'],
      ['/edu/course/2/lesson/4/1/practice/contest/273169/problem/A', '/edu/course/2/lesson/4/1/practice/contest/273169/submit/A'],
    ]) {
      expect(problemUrl(`${ON}${problem}?locale=ru#x`, '')).toBe(ON + problem);
      expect(submitUrl(ON + problem)).toBe(ON + submit);
    }
  });

  it('lead nowhere when the page isn’t about one problem', () => {
    for (const page of ['/contest/4', '/contest/4/problems', '/problemset', '/blog/entry/1', '/contest/4/problem/']) expect(submitUrl(ON + page)).toBeNull();
  });
});
