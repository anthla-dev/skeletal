import { startRunner } from './runner.js';

const TRACED_CALLS = 100;

let obey;

Error.stackTraceLimit = TRACED_CALLS;

self.onmessage = ({ data }) => {
  if (data instanceof WebAssembly.Module) obey = startRunner(data, (message, transfer) => self.postMessage(message, transfer));
  else obey(data).catch(reportError);
};
