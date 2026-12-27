import { CHECKER, EXAMPLES, INTERACTOR } from '../engine/contract';
import { indentWith, type TabSize } from './prefs';
import type { Checker } from './problem';

export type HelperFile = keyof typeof EXAMPLES;

export const helperTemplate = (name: HelperFile, tabSize: TabSize) => indentWith(EXAMPLES[name], tabSize);

export const helperOf = (checker: Checker): HelperFile | null => (checker === 'interactive' ? INTERACTOR : checker === 'custom' ? CHECKER : null);
