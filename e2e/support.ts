import { readFileSync } from 'node:fs';
import { expect, test as base, type Page } from '@playwright/test';

export interface SeedCase {
  id: string;
  input: string;
  expected?: string | null;
}

export interface SeedProblem {
  name?: string;
  source: string;
  tests: SeedCase[];
  timeLimitMs?: number;
  memoryLimitMb?: number;
  std?: 'c++20' | 'c++23';
  checker?: string;
  files?: Record<string, string>;
}

const clangVersion = JSON.parse(readFileSync('node_modules/@yowasp/clang/package.json', 'utf8')).version as string;

export const test = base.extend<{ policyHolds: void }>({
  policyHolds: [async ({ page }, runTest) => {
    const blocked: string[] = [];
    page.on('console', (message) => {
      if (/Content.Security.Policy/.test(message.text())) blocked.push(message.text());
    });
    await runTest();
    expect(blocked, 'the page broke its own Content-Security-Policy').toEqual([]);
  }, { auto: true }],
});

export const SAME_ORIGIN_FILE = `/clang/${clangVersion}/pch.json`;

export function record(problem: SeedProblem) {
  return {
    format: 1,
    savedAt: Date.now(),
    problem: {
      name: problem.name ?? 'E2E',
      time_limit_ms: problem.timeLimitMs ?? 2000,
      memory_limit_mb: problem.memoryLimitMb ?? 256,
      checker: problem.checker ?? 'tokens',
      eps: 1e-6,
      std: problem.std ?? 'c++23',
      source: problem.source,
      tests: problem.tests.map((t) => ({ id: t.id, input: t.input, expected: t.expected ?? null })),
      files: problem.files ?? {},
    },
  };
}

export async function openProblem(page: Page, problem: SeedProblem) {
  await page.goto(SAME_ORIGIN_FILE);
  await page.evaluate(async (saved) => {
    localStorage.clear();
    await new Promise<void>((resolve, reject) => {
      const open = indexedDB.open('skeletal-workspace', 1);
      open.onupgradeneeded = () => open.result.createObjectStore('workspace');
      open.onerror = () => reject(open.error);
      open.onsuccess = () => {
        const tx = open.result.transaction('workspace', 'readwrite');
        tx.objectStore('workspace').put(saved, 'problem');
        tx.oncomplete = () => {
          open.result.close();
          resolve();
        };
        tx.onabort = () => reject(tx.error);
      };
    });
  }, record(problem));
  await page.goto('/');
  await expect(page.locator('.monaco-editor').first()).toBeVisible({ timeout: 60_000 });
}

export async function runAll(page: Page, timeout = 240_000) {
  await page.getByRole('button', { name: /Run all cases/ }).click();
  await expect(page.locator('.run.stop')).toHaveCount(0, { timeout });
}

export async function caseTimes(page: Page): Promise<number[]> {
  return page.$$eval('.case .metrics span:first-child', (spans) => spans.map((s) => Number.parseInt(s.textContent ?? '', 10)));
}

export async function verdicts(page: Page): Promise<string[]> {
  return page.$$eval('.case .badge', (badges) => badges.map((b) => (b.textContent ?? '').trim()));
}
