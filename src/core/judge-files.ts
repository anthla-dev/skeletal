import type { TestCase } from './problem';

export const asFile = (contents: string) => {
  const text = contents.replace(/\r\n/g, '\n');
  return new TextEncoder().encode(text && !text.endsWith('\n') ? `${text}\n` : text);
};

export const judgeFiles = (test: Pick<TestCase, 'input' | 'expected'>, output: Uint8Array = new Uint8Array(0)) =>
  ({ 'input.txt': asFile(test.input), 'output.txt': output, 'answer.txt': asFile(test.expected ?? '') });
