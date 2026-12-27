import type { RunJob, RunnerMessage } from '../core/protocol';
import { startEngine } from '../engine/start';
import { post } from './post';
import { runProgram } from './program';

const STACK_LINES = 100;

Object.assign(Error, { stackTraceLimit: STACK_LINES });

const send = (message: RunnerMessage, transfer: Transferable[] = []) => post(message, transfer);

self.onmessage = async ({ data }: MessageEvent<RunJob>) => {
  startEngine(data.engine);
  const result = await runProgram(data, () => send({ type: 'started' }), () => send({ type: 'finished' }));
  send({ type: 'result', ...result }, [result.stdout.buffer, result.stderr.buffer]);
};
