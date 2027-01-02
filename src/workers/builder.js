import { openSystem } from './system.js';

export function openBuilder(module) {
  const system = openSystem(module);
  const { rust, imports, put, reply } = system;
  const answer = (length) => JSON.parse(new TextDecoder().decode(reply(length)));

  function run(start) {
    try {
      system.program = start(imports);
      system.program._start();
      return '';
    } catch (error) {
      return String(error?.message || error);
    }
  }

  return {
    give(name, contents) {
      put(name);
      put(contents);
      rust.give();
    },

    open(order) {
      put(JSON.stringify(order));
      return answer(rust.open());
    },

    build(start) {
      while (rust.next()) {
        put(run(start));
        rust.ran();
      }
      system.program = null;
      const built = answer(rust.built());
      const length = rust.made();
      return { ...built, made: length < 0 ? null : reply(length).slice() };
    },
  };
}
