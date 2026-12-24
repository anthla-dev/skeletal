import { act, createElement, type ComponentProps } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Recovery, StartFailure } from './Recovery';

let root: Root;
let broken = true;

const workspace = { download: vi.fn<() => void>(), downloadProblem: vi.fn<() => string | null>(() => null), recover: vi.fn<() => void>() };

function Panel() {
  if (broken) throw new TypeError('the panel broke');
  return createElement('p', null, 'the panel works');
}

const show = () => act(() => root.render(createElement(Recovery, { workspace } as unknown as ComponentProps<typeof Recovery>, createElement(Panel))));
const press = (name: string) => act(() => [...document.querySelectorAll('button')].find((b) => b.textContent?.includes(name))?.click());
const text = () => document.body.textContent ?? '';

describe('an error while the page draws', () => {
  beforeEach(() => {
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
    vi.spyOn(console, 'error').mockImplementation(() => {});
    broken = true;
    root = createRoot(document.body.appendChild(document.createElement('div')));
  });

  afterEach(async () => {
    await act(() => root.unmount());
    document.body.replaceChildren();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    workspace.download.mockClear();
    workspace.downloadProblem.mockClear();
    workspace.recover.mockClear();
  });

  it('shows a way to download the work instead of an empty page', async () => {
    await show();
    expect(document.querySelector('[role=alert]')?.textContent).toContain('Your code, cases and files are still here');
    expect(document.querySelector('pre')?.textContent).toMatch(/^TypeError: the panel broke\n.*Panel/);
    expect(document.activeElement?.textContent).toContain('Download problem');
    await press('Download problem');
    expect(workspace.downloadProblem).toHaveBeenCalledTimes(1);
    await press('Download .cpp');
    expect(workspace.download).toHaveBeenCalledTimes(1);
  });

  it('keeps Ctrl+S and Ctrl+Shift+S for downloading', async () => {
    await show();
    const save = new KeyboardEvent('keydown', { key: 's', ctrlKey: true, cancelable: true });
    window.dispatchEvent(save);
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 's' }));
    expect(save.defaultPrevented).toBe(true);
    expect(workspace.download).toHaveBeenCalledTimes(1);
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'S', ctrlKey: true, shiftKey: true }));
    expect([workspace.download.mock.calls.length, workspace.downloadProblem.mock.calls.length]).toEqual([1, 1]);
  });

  it('comes back when trying again fails too, and leaves once it works', async () => {
    await show();
    await press('Try again');
    expect(workspace.recover).toHaveBeenCalledTimes(1);
    expect(text()).toContain('Something on this page broke');
    broken = false;
    await press('Try again');
    expect(workspace.recover).toHaveBeenCalledTimes(2);
    expect(text()).toBe('the panel works');
  });

  it('says so when the page can’t start at all, whatever was thrown', async () => {
    await act(() => root.render(createElement(StartFailure, { error: 'no workers here' })));
    expect(text()).toContain('Skeletal couldn’t start');
    expect(document.querySelector('pre')?.textContent).toBe('no workers here');
    expect(document.querySelectorAll('button')).toHaveLength(0);
  });
});
