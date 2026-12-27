import { obey, start } from './runner.js';

const TRACED_CALLS = 100;

Error.stackTraceLimit = TRACED_CALLS;

self.onmessage = ({ data }) => {
  if (data instanceof WebAssembly.Module) start(data, (message, transfer) => self.postMessage(message, transfer));
  else obey(data).catch(reportError);
};
