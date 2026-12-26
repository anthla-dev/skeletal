export interface Said {
  code: number;
  stdout: string;
  stderr: string;
  timedOut: boolean;
  truncated: boolean;
  ran: boolean;
  ms: number | null;
  build: Partial<Said> | null;
}

const linesOf = (text = '') => (text ? text.replace(/\n$/, '').split('\n').map((line) => ({ text: line })) : []);

const answerOf = ({ code = 0, stdout, stderr, timedOut = false, truncated = false, ran = false, ms, build }: Partial<Said>): object => ({
  code,
  stdout: linesOf(stdout),
  stderr: linesOf(stderr),
  timedOut,
  truncated,
  didExecute: ran,
  ...(typeof ms === 'number' && { execTime: ms }),
  ...(build && { buildResult: answerOf(build) }),
});

export const answered = (said: Partial<Said>) => ({ status: 200, text: JSON.stringify(answerOf(said)) });
