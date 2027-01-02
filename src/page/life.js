const endings = new Map();

export function keep(thing, ending) {
  endings.set(thing, ending);
  return thing;
}

export function end(thing) {
  endings.get(thing)?.();
  endings.delete(thing);
}

export const endEverything = () => [...endings.keys()].forEach(end);
