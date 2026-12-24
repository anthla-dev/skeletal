import { describe, expect, it } from 'vitest';
import { nameProblem, nextInputName } from './files';
import { caseTab } from './case-text';
import { freshProblem, withCase, withFile, withoutCase, type Problem } from './problem';
import { closeTab, openTab, renameTab, tabTitle, visibleTabs } from './tabs';

const withFiles = (...names: string[]): Problem => names.reduce((p, name) => withFile(p, name, ''), freshProblem(''));

describe('editor tabs', () => {
  it('opens a file once and shows it', () => {
    let t = openTab({ open: [], active: 'main.cpp' }, 'in1');
    t = openTab(t, 'in2');
    t = openTab(t, 'in1');
    expect(t).toEqual({ open: ['in1', 'in2'], active: 'in1' });
    expect(openTab(t, 'main.cpp')).toEqual({ open: ['in1', 'in2'], active: 'main.cpp' });
  });

  it('shows the tab to the left when the showing one closes', () => {
    const t = { open: ['in1', 'in2', 'in3'], active: 'in2' };
    expect(closeTab(t, 'in2')).toEqual({ open: ['in1', 'in3'], active: 'in1' });
    expect(closeTab({ open: ['in1'], active: 'in1' }, 'in1')).toEqual({ open: [], active: 'main.cpp' });
    expect(closeTab(t, 'in3')).toEqual({ open: ['in1', 'in2'], active: 'in2' });
  });

  it('drops tabs whose file is gone', () => {
    expect(visibleTabs({ open: ['in1', 'out1'], active: 'out1' }, withFiles('in1'), false)).toEqual({ open: ['in1'], active: 'main.cpp' });
  });

  it('can give every file a tab, after the ones already open', () => {
    const p = withFiles('in1', 'in2', 'out1');
    expect(visibleTabs({ open: ['in2'], active: 'in2' }, p, false)).toEqual({ open: ['in2'], active: 'in2' });
    expect(visibleTabs({ open: ['in2'], active: 'in2' }, p, true)).toEqual({ open: ['in2', 'in1', 'out1'], active: 'in2' });
  });

  it('names a case’s tab after the case it is now, and drops it with the case', () => {
    let p = withCase(freshProblem(''), 'b');
    const first = p.tests[0]!.id;
    const tabs = { open: [caseTab(first, 'expected'), 'in1', caseTab('b', 'input')], active: caseTab(first, 'expected') };
    expect(tabs.open.map((name) => tabTitle(p, name))).toEqual(['Case 1 expected output', 'in1', 'Case 2 input']);
    expect(tabTitle({ ...p, checker: 'interactive' }, caseTab(first, 'expected'))).toBe('Case 1 answer');
    expect(tabTitle({ ...p, checker: 'custom' }, caseTab(first, 'expected'))).toBe('Case 1 answer');
    p = withoutCase(p, first);
    expect(visibleTabs(tabs, p, false)).toEqual({ open: [caseTab('b', 'input')], active: 'main.cpp' });
    expect(tabTitle(p, caseTab('b', 'input'))).toBe('Case 1 input');
  });

  it('renames a tab in place', () => {
    expect(renameTab({ open: ['in1', 'in2'], active: 'in1' }, 'in1', 'big')).toEqual({ open: ['big', 'in2'], active: 'big' });
  });

  it('picks the next free inN name', () => {
    expect(nextInputName({})).toBe('in1');
    expect(nextInputName({ in1: '', in2: '', in4: '' })).toBe('in3');
  });

  it('explains names that cannot be used', () => {
    expect(nameProblem('in1', { in1: '' })).toBe('in1 already exists');
    expect(nameProblem('main.cpp', {})).toBe('main.cpp is the solution');
    expect(nameProblem('a b', {})).toBe('Use letters, digits, dots, dashes and underscores');
    expect(nameProblem('in1', { in1: '' }, 'in1')).toBeNull();
    expect(nameProblem('brute.cpp', { in1: '' })).toBeNull();
  });
});
