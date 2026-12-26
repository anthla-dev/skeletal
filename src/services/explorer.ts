import { EXPLORER_HOST } from '../engine/contract';

export interface Reply {
  status: number;
  text: string;
}

interface Question {
  reply: Promise<Reply | null>;
  cancel: () => void;
}

const UNREACHABLE: Reply = { status: 0, text: '' };

export const compileUrl = (compiler: string) => `https://${EXPLORER_HOST}/api/compiler/${compiler}/compile`;

export function send(compiler: string, body: string): Question {
  const controller = new AbortController();
  const ask = async (): Promise<Reply> => {
    const answer = await fetch(compileUrl(compiler), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
      body,
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      signal: controller.signal,
    });
    if (!answer.ok) return { status: answer.status, text: answer.headers.get('Retry-After') ?? '' };
    return { status: answer.status, text: await answer.text().catch(() => '') };
  };
  return {
    reply: ask().catch(() => UNREACHABLE).then((reply) => (controller.signal.aborted ? null : reply)),
    cancel: () => controller.abort(),
  };
}
