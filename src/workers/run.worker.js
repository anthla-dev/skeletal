import { startRunner } from './runner.js';

const TRACED_CALLS = 100;

let obey;

Error.stackTraceLimit = TRACED_CALLS;

self.onmessage = ({ data }) => {
  if (obey) obey(data).catch(reportError);
  else obey = startRunner(data.module, (message, transfer) => self.postMessage(message, transfer));
};
