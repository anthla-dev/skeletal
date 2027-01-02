const STACK_LINES = 8;

export function describe(error) {
  if (!(error instanceof Error)) return String(error);
  const title = `${error.name}: ${error.message}`;
  const stack = (error.stack ?? '').replace(title, '').trim().split('\n').slice(0, STACK_LINES);
  return [title, ...stack.map((line) => line.trim())].join('\n').trim();
}
