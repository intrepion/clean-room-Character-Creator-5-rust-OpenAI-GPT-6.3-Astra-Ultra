import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { expect, test } from '@playwright/test';

const binary = process.env.SITTERLIGHT_TEST_SERVER;
const token = 'a'.repeat(64);
test('private sync saves, retries a lost response, restores and protects a conflicting edit', async ({
  page,
}, testInfo) => {
  test.skip(!binary, 'Run with a local SITTERLIGHT_TEST_SERVER executable.');
  const server = spawn(binary!, [], {
    env: {
      ...process.env,
      SITTERLIGHT_DB: testInfo.outputPath('private.sqlite3'),
      SITTERLIGHT_LISTEN: '127.0.0.1:0',
      SITTERLIGHT_ORIGIN: 'http://127.0.0.1:4392',
      SITTERLIGHT_CREDENTIALS: 'alice:' + token,
    },
  });
  try {
    const [line] = await Promise.race([
      once(server.stdout, 'data'),
      once(server, 'exit').then(() => {
        throw Error('Server failed to start');
      }),
    ]);
    const url = String(line).trim().split(' ').at(-1)!;
    const click = (name: string) => page.getByRole('button', { name, exact: true }).click();
    const start = async () => {
      await click('Project and variations');
      await click('Private sync');
      await page.getByLabel('Server origin').fill(url);
      await page.getByLabel('Project ID').fill('rowan');
      const secret = page.getByLabel('Access token');
      await expect(secret).toHaveValue('');
      await secret.fill(token);
    };
    await page.goto('./');
    const jaw = page.getByRole('slider', { name: 'Jaw width' });
    await jaw.press('End');
    await start();
    await page.route(
      '**/Publish',
      async (route) => {
        const response = await route.fetch();
        expect(response.ok()).toBeTruthy();
        await route.abort('connectionfailed');
      },
      { times: 1 },
    );
    await click('Publish');
    await expect(page.getByText(/Retry the same/)).toBeVisible();
    await click('Publish');
    await expect(page.getByText('Published revision 1.')).toBeVisible();
    await click('Open latest as copy');
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(jaw).toHaveValue('100');
    await jaw.press('Home');
    await expect(jaw).toHaveValue('-100');
    await start();
    await click('Publish');
    await expect(page.getByText('Published revision 2.')).toBeVisible();
    await click('Close');
    await click('Open project');
    await page.locator('#recent button:enabled').first().click();
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(jaw).toHaveValue('100');
    await jaw.press('ArrowLeft');
    await expect(jaw).toHaveValue('99');
    await start();
    await click('Publish');
    await expect(page.getByText(/Revision changed/)).toBeVisible();
    await click('History');
    await expect(page.getByRole('button', { name: /Open revision/ })).toHaveCount(2);
    await click('Open revision 2 as copy');
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(jaw).toHaveValue('-100');
    await page.reload();
    await expect(jaw).toHaveValue('-100');
    await click('Open project');
    await expect(page.locator('#recent button')).toHaveCount(3);
  } finally {
    if (server.exitCode === null) server.kill();
  }
});

test('editing a server address clears the token and rejects remote HTTP', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Project and variations' }).click();
  await page.getByRole('button', { name: 'Private sync' }).click();
  const secret = page.getByLabel('Access token');
  await secret.fill(token);
  await page.getByLabel('Server origin').fill('http://untrusted.invalid');
  await expect(secret).toHaveValue('', { timeout: 800 });
  await page.getByLabel('Project ID').fill('rowan');
  await secret.fill(token);
  await page.getByRole('button', { name: 'Publish' }).click();
  await expect(page.getByText(/Use an HTTPS origin/)).toBeVisible();
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(page.getByRole('slider', { name: 'Jaw width' })).toHaveValue('0');
});
