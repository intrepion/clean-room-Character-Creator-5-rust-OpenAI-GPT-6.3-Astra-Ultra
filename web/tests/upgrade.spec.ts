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

for (const open of ['resume', 'library'] as const) {
  test(
    'offline upgrade keeps exact version 1 bytes after later edits via ' + open,
    async ({ page, context }) => {
      const bytes = await readFile('../fixtures/rowan.sitterlight');
      await page.goto('./');
      const jaw = page.getByRole('slider', { name: 'Jaw width' });
      await expect(jaw).toHaveValue('0');
      await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
      // Seed the browser with the IndexedDB record written by the previous editor.
      await page.evaluate(
        ({ data, active }) =>
          new Promise<void>((resolve, reject) => {
            const request = indexedDB.open('Sitterlight:' + location.pathname);
            request.onerror = () => reject(request.error);
            request.onsuccess = () => {
              const db = request.result;
              const tx = db.transaction(['saves', 'index'], 'readwrite');
              const slot = { id: 'rowan', revision: 'old', name: 'Rowan', stamp: 1 };
              tx.objectStore('index').put(slot, slot.id);
              tx.objectStore('saves').put({ ...slot, bytes: new Uint8Array(data) }, slot.id);
              if (active) tx.objectStore('saves').put(slot.id, 'active');
              tx.oncomplete = () => {
                db.close();
                resolve();
              };
              tx.onabort = () => reject(tx.error);
            };
          }),
        { data: [...bytes], active: open === 'resume' },
      );
      const openProjects = () => page.getByRole('button', { name: 'Open project' }).click();
      await context.setOffline(true);
      await page.reload();
      if (open === 'library') {
        await expect(jaw).toHaveValue('0');
        await openProjects();
        await page.getByRole('button', { name: /Rowan/ }).click();
      }
      await expect(jaw).toHaveValue('-16');
      for (const key of ['End', 'Home']) {
        await jaw.press(key);
        await expect(page.getByText('Saved locally', { exact: true })).toBeVisible();
      }
      await page.reload();
      await expect(jaw).toHaveValue('-100');
      await openProjects();
      const original = page.getByRole('button', { name: 'Download pre-upgrade original' });
      await expect(original).toBeVisible();
      const downloaded = page.waitForEvent('download');
      await original.click();
      expect(await readFile(await (await downloaded).path())).toEqual(bytes);
      await page.getByRole('button', { name: 'Recover previous save as a copy' }).click();
      await expect(jaw).toHaveValue('100');
      await openProjects();
      await expect(original).toBeHidden();
    },
  );
}
