import { useEffect, useEffectEvent, type RefObject } from 'react';

type Target = Window | Document | RefObject<HTMLElement | null>;
type EventOf<K extends string> = K extends keyof WindowEventMap ? WindowEventMap[K] : K extends keyof DocumentEventMap ? DocumentEventMap[K] : Event;

export function useEventListener<K extends string>(
  target: Target,
  type: K,
  handler: (event: EventOf<K>) => void,
  { enabled = true }: { enabled?: boolean } = {},
) {
  const onEvent = useEffectEvent((event: Event) => handler(event as EventOf<K>));
  useEffect(() => {
    const node = 'current' in target ? target.current : target;
    if (!enabled || !node) return;
    const listener = (event: Event) => onEvent(event);
    node.addEventListener(type, listener);
    return () => node.removeEventListener(type, listener);
  }, [target, type, enabled]);
}
