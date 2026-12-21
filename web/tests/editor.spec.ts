import { readFile } from 'node:fs/promises';
import sharp from 'sharp';
import { expect, test } from '@playwright/test';
test('fresh launch opens a live portrait and editable shape controls', async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('slider', { name: 'Jaw width' })).toHaveValue('0');
  await expect(page.getByTestId('backend')).toHaveText(/WebGPU|WebGL2/);
  await expect(page.locator('canvas')).toBeVisible();
  const manifest = await page.evaluate(async () => {
    const url = document.querySelector<HTMLLinkElement>('link[rel=manifest]')!.href;
    const json = await (await fetch(url)).json();
    return [new URL(json.scope, url).href, new URL(json.start_url, url).href];
  });
  expect(manifest).toEqual([page.url(), page.url()]);
  const portrait = async () => {
    const box = (await page.locator('canvas').boundingBox())!;
    const screenshot = await page.screenshot({
      clip: {
        x: Math.round(box.x + box.width / 2) - 90,
        y: Math.round(box.y + box.height / 2) - 130,
        width: 180,
        height: 250,
      },
    });
    const stats = await sharp(screenshot).stats();
    return stats.channels[0].mean - stats.channels[2].mean;
  };
  // Skin is distinctly warmer than clay at matched framing. This also rejects blank surfaces.
  await expect.poll(portrait).toBeGreaterThan(45);
  await page.screenshot({ path: test.info().outputPath('portrait.png') });
  await page.getByRole('button', { name: 'Clay material' }).click();
  await expect.poll(portrait).toBeLessThan(30);
  await page.screenshot({ path: test.info().outputPath('clay.png') });
});

test('edit, undo, redo, search and reset a region independently', async ({ page }) => {
  await page.goto('./');
  const jaw = page.getByRole('slider', { name: 'Jaw width' });
  await jaw.press('End');
  await expect(jaw).toHaveValue('100');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(jaw).toHaveValue('0');
  await page.getByRole('button', { name: 'Redo' }).click();
  await expect(jaw).toHaveValue('100');
  const search = page.getByRole('searchbox');
  await search.fill('pigment');
  const skin = page.getByRole('spinbutton', { name: 'Pigmentation value' });
  await skin.fill('60');
  await skin.press('Enter');
  await page.getByRole('button', { name: 'Skin', exact: true }).click();
  await expect(skin).toHaveValue('60');
  await page.getByRole('button', { name: 'Reset region' }).click();
  await expect(skin).toHaveValue('0');
  await page.getByRole('button', { name: 'Face', exact: true }).click();
  await expect(jaw).toHaveValue('100');
});

test('offline reload preserves separate named variations and recovers failed imports', async ({
  page,
  context,
}) => {
  await page.goto('./');
  const jaw = page.getByRole('slider', { name: 'Jaw width' });
  await jaw.press('Home');
  await page.getByRole('button', { name: 'Project and variations' }).click();
  await page.getByRole('textbox', { name: 'Variation name' }).fill('Rowan');
  await page.getByRole('button', { name: 'Create variation' }).click();
  await jaw.press('End');
  await expect(page.getByText('Saved locally', { exact: true })).toBeVisible();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Save project' }).click();
  const artifact = await download;
  expect(artifact.suggestedFilename()).toBe('Rowan.sitterlight');
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
  await context.setOffline(true);
  await page.reload();
  await expect(jaw).toHaveValue('100');
  await expect(page.getByTestId('backend')).toHaveText(/WebGPU|WebGL2/);
  await page.getByRole('button', { name: 'Project and variations' }).click();
  await page.getByRole('button', { name: 'Untitled', exact: true }).click();
  await expect(jaw).toHaveValue('-100');
  await page.getByRole('button', { name: 'Open project' }).click();
  await page
    .locator('input[type=file]')
    .setInputFiles({ name: 'bad.sitterlight', mimeType: 'application/json', buffer: Buffer.from('[') });
  await expect(page.getByRole('alert')).toContainText('Could not open');
  await expect(jaw).toHaveValue('-100');
  await page.locator('input[type=file]').setInputFiles(await artifact.path());
  await page.getByRole('button', { name: 'Open as separate copy' }).click();
  await expect(jaw).toHaveValue('100');
});

test('graphics unavailable still permits project and self contained GLB download', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'gpu', { value: undefined });
    Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', { value: () => null });
  });
  await page.goto('./');
  await expect(page.getByText('No graphics', { exact: true })).toBeVisible();
  await page.getByRole('slider', { name: 'Head width' }).press('End');
  for (const action of ['Save project', 'Export GLB']) {
    const downloaded = page.waitForEvent('download');
    await page.getByRole('button', { name: action }).click();
    const file = await downloaded;
    const data = await readFile(await file.path());
    if (action === 'Export GLB') {
      expect(data.toString('ascii', 0, 4)).toBe('glTF');
      const scene = JSON.parse(data.toString('utf8', 20, 20 + data.readUInt32LE(12)));
      expect(scene.meshes.length).toBeGreaterThan(0);
      expect(scene.images.length).toBeGreaterThan(0);
      expect([...scene.buffers, ...scene.images].every((item) => !item.uri)).toBe(true);
    } else expect(JSON.parse(data.toString()).fingerprint).toMatch(/^[0-9a-f]{64}$/);
  }
});

test('WebGL2 fallback supports pick, one-drag undo, projection, orbit and compare', async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }));
  await page.goto('./');
  await expect(page.getByTestId('backend')).toHaveText('WebGL2');
  const canvas = page.locator('canvas');
  const bounds = (await canvas.boundingBox())!;
  const x = bounds.x + bounds.width / 2,
    y = bounds.y + bounds.height * 0.48;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 30, y, { steps: 5 });
  await page.mouse.up();
  await expect(page.getByRole('button', { name: 'Undo' })).toBeEnabled();
  await expect(page.locator('.field.modified')).toHaveCount(1);
  await page.getByRole('button', { name: 'Compare' }).click();
  await expect(page.getByText('Original shape', { exact: true })).toBeVisible();
  await page.keyboard.press('c');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.locator('.field.modified')).toHaveCount(0);
  await page.getByRole('button', { name: 'Profile', exact: true }).click();
  await page.getByRole('button', { name: 'Clay material' }).click();
  await expect(page.getByRole('button', { name: 'Clay material' })).toHaveAttribute('aria-pressed', 'true');
  await page.getByRole('button', { name: 'Orthographic camera' }).click();
  await expect(page.getByRole('button', { name: 'Orthographic camera' })).toHaveText('Orthographic');
});

test.describe('narrow touch layout', () => {
  test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  test('tap full body and adjust the height', async ({ page }) => {
    await page.goto('./');
    await expect(page.getByTestId('backend')).toHaveText(/WebGPU|WebGL2/);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(390);
    await page.getByRole('button', { name: 'Body', exact: true }).tap();
    await expect(page.getByRole('button', { name: 'Full body' })).toHaveAttribute('aria-pressed', 'true');
    await page.getByRole('slider', { name: 'Height (cm)' }).tap({ position: { x: 30, y: 12 } });
    await expect(page.getByRole('spinbutton', { name: 'Height (cm) value' })).not.toHaveValue('174');
  });
});

test('switching projects preserves the previous save for recovery', async ({ page }) => {
  await page.goto('./');
  const jaw = page.getByRole('slider', { name: 'Jaw width' });
  await jaw.press('Home');
  await jaw.press('End');
  await expect(page.getByText('Saved locally', { exact: true })).toBeVisible();
  const action = (name: string) => page.getByRole('button', { name, exact: true }).click();
  await action('Project and variations');
  await action('New project');
  await action('Open project');
  await page.getByRole('button', { name: /Untitled • /, disabled: false }).click();
  await expect(jaw).toHaveValue('100');
  await action('Open project');
  await action('Recover previous save as a copy');
  await expect(jaw).toHaveValue('-100');
});

test('divergent browser tabs retain both edits', async ({ page, context }) => {
  await page.goto('./');
  const jaw = page.getByRole('slider', { name: 'Jaw width' });
  await jaw.press('End');
  await expect(page.getByText('Saved locally', { exact: true })).toBeVisible();
  const other = await context.newPage();
  await other.goto('./');
  const stale = other.getByRole('slider', { name: 'Jaw width' });
  await expect(stale).toHaveValue('100');
  await jaw.press('Home');
  await expect(page.getByText('Saved locally', { exact: true })).toBeVisible();
  const conflict = other.waitForEvent('dialog');
  const action = stale.press('ArrowLeft');
  const dialog = await conflict;
  expect(dialog.message()).toContain('Both copies');
  await dialog.accept();
  await action;
  await expect(stale).toHaveValue('99');
  await other.getByRole('button', { name: 'Open project' }).click();
  await other.getByRole('button', { name: /Untitled • /, disabled: false }).click();
  await expect(stale).toHaveValue('-100');
});

test('fixture import and Wasm replay preserve the native fingerprint', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Open project' }).click();
  await page.locator('input[type=file]').setInputFiles('../fixtures/rowan.sitterlight');
  await page.getByRole('button', { name: 'Open as separate copy' }).click();
  await expect(page.getByRole('slider', { name: 'Jaw width' })).toHaveValue('-16');
  const downloaded = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Save project' }).click();
  const file = await downloaded;
  expect(JSON.parse(await readFile(await file.path(), 'utf8')).fingerprint).toBe(
    '500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e',
  );
});

test('pose checks change the visible model while rigged export retains the rest pose', async ({ page }) => {
  await page.goto('./');
  await expect(page.getByTestId('backend')).toHaveText(/WebGPU|WebGL2/);
  const view = page.locator('canvas');
  const before = await view.screenshot();
  const menu = page.getByRole('combobox', { name: 'Pose preview' });
  await menu.selectOption({ label: 'Smile' });
  await expect.poll(async () => (await view.screenshot()).equals(before)).toBe(false);
  await menu.selectOption({ label: 'Rest' });
  await expect.poll(async () => (await view.screenshot()).equals(before)).toBe(true);
  await expect(page.getByRole('button', { name: 'Undo' })).toBeDisabled();
  await page.getByRole('button', { name: 'Project and variations' }).click();
  const pending = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Export rigged GLB' }).click();
  const file = await readFile(await (await pending).path());
  const doc = JSON.parse(file.toString('utf8', 20, 20 + file.readUInt32LE(12)));
  expect(doc.skins[0].joints).toHaveLength(17);
  expect(doc.meshes[0].extras.targetNames).toEqual(['Blink', 'Smile']);
});

test('project actions become available only after the editor can handle them', async ({ page }) => {
  const wasm = /\.wasm(?:\?.*)?$/;
  const pending = Promise.withResolvers<void>();
  const requested = page.waitForRequest(wasm);
  await page.route(wasm, async (route) => {
    await pending.promise;
    await route.continue();
  });
  const projects = page.getByRole('button', { name: 'Project and variations' });
  try {
    await page.goto('./', { waitUntil: 'domcontentloaded' });
    await requested;
    await expect(projects).toBeVisible();
    await page.keyboard.press('Tab');
    await expect(projects).not.toBeFocused({ timeout: 1500 });
  } finally {
    pending.resolve();
  }
  await projects.click();
  await expect(page.getByRole('dialog', { name: 'Project & variations' })).toBeVisible();
});
