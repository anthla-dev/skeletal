import { describe, expect, it } from 'vitest';
import { closeReader, closeWriter, createPipe, pipeRead, pipeState, pipeWrite, stuck, type PipeState } from './pipe';

const bytes = (text: string) => new TextEncoder().encode(text);
const text = (data: Uint8Array | null) => (data === null ? null : new TextDecoder().decode(data));

describe('pipe', () => {
  it('passes bytes through in order and reads at most what was asked for', () => {
    const pipe = createPipe(16);
    expect(pipeWrite(pipe, bytes('hello '))).toBe(true);
    expect(pipeWrite(pipe, bytes('world'))).toBe(true);
    expect(text(pipeRead(pipe, 4))).toBe('hell');
    expect(text(pipeRead(pipe, 100))).toBe('o world');
    expect(pipeState(pipe)).toMatchObject({ written: 11, read: 11, readerWaiting: false, writerWaiting: false });
  });

  it('wraps around the end of its buffer', () => {
    const pipe = createPipe(8);
    let sent = '';
    let got = '';
    for (let i = 0; i < 50; i++) {
      const chunk = `${i % 10}${'abcdef'.slice(0, i % 6)}`;
      sent += chunk;
      expect(pipeWrite(pipe, bytes(chunk))).toBe(true);
      got += text(pipeRead(pipe, 8));
    }
    expect(got).toBe(sent);
  });

  it('gives the rest and then the end once the writer closes', () => {
    const pipe = createPipe(16);
    pipeWrite(pipe, bytes('42\n'));
    closeWriter(pipe);
    expect(text(pipeRead(pipe, 16))).toBe('42\n');
    expect(pipeRead(pipe, 16)).toBeNull();
    expect(pipeRead(pipe, 16)).toBeNull();
  });

  it('refuses writes once the reader has gone', () => {
    const pipe = createPipe(16);
    closeReader(pipe);
    expect(pipeWrite(pipe, bytes('x'))).toBe(false);
  });

  it('calls it stuck only when both sides wait and nothing moved', () => {
    const idle: PipeState = { written: 3, read: 3, readerWaiting: false, writerWaiting: false };
    const reading = { ...idle, readerWaiting: true };
    const writing = { ...idle, writerWaiting: true };
    expect(stuck([reading, reading], [reading, reading])).toBe(true);
    expect(stuck([writing, writing], [writing, writing])).toBe(true);
    expect(stuck([reading, idle], [reading, idle])).toBe(false);
    expect(stuck([idle, reading], [idle, reading])).toBe(false);
    expect(stuck([reading, reading], [{ ...reading, written: 4 }, reading])).toBe(false);
  });
});
