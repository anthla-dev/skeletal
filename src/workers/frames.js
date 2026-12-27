const END_OF_HEAD = '\r\n\r\n';
const LENGTH = /content-length:\s*(\d+)/i;
const FIRST_BYTES = 4096;

export function frameReader(onMessage) {
  const decoder = new TextDecoder();
  let buffer = new Uint8Array(FIRST_BYTES);
  let used = 0;
  let length = null;

  const isEndOfHead = () => {
    for (let i = 1; i <= END_OF_HEAD.length; i++) if (buffer[used - i] !== END_OF_HEAD.charCodeAt(END_OF_HEAD.length - i)) return false;
    return true;
  };

  const take = () => {
    const text = decoder.decode(buffer.subarray(0, used));
    used = 0;
    return text;
  };

  return (byte) => {
    if (used === buffer.length) {
      const grown = new Uint8Array(buffer.length * 2);
      grown.set(buffer);
      buffer = grown;
    }
    buffer[used++] = byte;
    if (length === null) {
      if (isEndOfHead()) length = Number(LENGTH.exec(take())?.[1] ?? 0);
    } else if (used === length) {
      length = null;
      onMessage(JSON.parse(take()));
    }
  };
}
