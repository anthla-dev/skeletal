import { expect, test, type Locator } from '@playwright/test';
import { openProblem } from './support';

const style = (locator: Locator, property: string) => locator.evaluate((el, name) => getComputedStyle(el).getPropertyValue(name), property);

test.describe('the VS Code look', () => {
  test.beforeEach(async ({ page }) => {
    await openProblem(page, { source: '#include <bits/stdc++.h>\nint main() {\n    return 0;\n}\n', tests: [{ id: 'a', input: '1', expected: '1' }] });
  });

  test('keeps Dark+ colours, fonts and bar sizes', async ({ page }) => {
    expect(await style(page.locator('.monaco-editor .monaco-editor-background').first(), 'background-color')).toBe('rgb(30, 30, 30)');
    expect(await style(page.locator('.titlebar'), 'height')).toBe('35px');
    expect(await style(page.locator('.status-bar'), 'height')).toBe('28px');
    expect(await style(page.locator('.status-bar'), 'font-size')).toBe('12px');
    expect(await style(page.locator('.titlebar'), 'background-image')).toBe('none');
    const keyword = page.locator('.monaco-editor .view-line span span').filter({ hasText: /^int$/ }).first();
    expect(await style(keyword, 'color')).toBe('rgb(86, 156, 214)');
  });

  test('looks the same as the saved screenshot', async ({ page }) => {
    test.skip(!process.env.VISUAL, 'Screenshots differ between machines; the visual CI job runs these.');
    await page.mouse.move(0, 0);
    await expect(page).toHaveScreenshot('workbench.png', { maxDiffPixelRatio: 0.01, animations: 'disabled', caret: 'hide' });
  });
});
