import type { RunJob, RunnerMessage } from '../core/protocol';
import { post } from './post';
import { runProgram } from './program';

const send = (message: RunnerMessage, transfer: Transferable[] = []) => post(message, transfer);

self.onmessage = async (e: MessageEvent<RunJob>) => {
  const result = await runProgram(e.data, () => send({ type: 'started' }), () => send({ type: 'finished' }));
  send({ type: 'result', ...result }, [result.stdout.buffer, result.stderr.buffer]);
};
