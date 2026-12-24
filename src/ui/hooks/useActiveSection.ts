import { useState } from 'react';
import { useEventListener } from './useEventListener';

export function useActiveSection(ids: readonly string[], offset: number): string | null {
  const [active, setActive] = useState<string | null>(null);
  const update = () => {
    const page = document.documentElement;
    const atEnd = page.scrollTop + page.clientHeight >= page.scrollHeight - 1;
    const reached = ids.filter((id) => (document.getElementById(id)?.getBoundingClientRect().top ?? Infinity) <= offset);
    setActive((atEnd && page.scrollTop > 0 ? ids.at(-1) : reached.at(-1)) ?? null);
  };
  useEventListener(window, 'scroll', update);
  useEventListener(window, 'resize', update);
  return active;
}
