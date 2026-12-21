import { test, expect } from '@playwright/test';
import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

test('offline reopening uses updated assets without replacing local projects', async ({ page, context }) => {
  test.skip(!!process.env.PUBLISHED_URL, 'Runs against isolated test releases');
  const { preview } = await import('../scripts/serve.mjs');
  const folder = await mkdtemp(join(tmpdir(), 'sitterlight-test-'));
  await cp('dist', folder, { recursive: true });
  const server = await preview(folder, 0);
  const base = process.env.BASE_PATH || '/';
  const url = 'http://127.0.0.1:' + server.address().port + base;
  try {
    await page.goto(url);
    const slider = page.getByRole('slider', { name: 'Nose width' });
    await slider.press('Home');
    await expect(page.getByText('Saved locally', { exact: true })).toBeVisible();
    await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
    for (const [file, needle, replacement] of [
      ['index.html', 'Character studio', 'Upgraded studio'],
      ['sw.js', 'const VERSION=', 'const VERSION="updated-"+'],
    ]) {
      const path = join(folder, file);
      await writeFile(path, (await readFile(path, 'utf8')).replace(needle, replacement));
    }
    await page.evaluate(async () => {
      const registration = await navigator.serviceWorker.ready;
      await registration.update();
    });
    await expect
      .poll(() => page.evaluate(async () => !!(await navigator.serviceWorker.ready).waiting))
      .toBe(true);
    await page.close();
    const next = await context.newPage();
    await next.goto(url);
    await expect(next).toHaveTitle(/Upgraded studio/);
    await context.setOffline(true);
    await next.reload();
    await expect(next).toHaveTitle(/Upgraded studio/);
    await expect(next.getByRole('slider', { name: 'Nose width' })).toHaveValue('-100');
  } finally {
    server.closeAllConnections();
    server.close();
    await rm(folder, { recursive: true, force: true });
  }
});
