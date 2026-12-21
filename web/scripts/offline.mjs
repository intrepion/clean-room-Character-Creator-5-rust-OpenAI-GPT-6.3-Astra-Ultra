// Derive the cache key from exactly what ships. No user bytes enter CacheStorage.
import { createHash } from 'node:crypto';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import sharp from 'sharp';
import { execFileSync } from 'node:child_process';

const out = 'dist';
const worker = await readFile('scripts/worker.js', 'utf8');
const hash = createHash('sha256').update(worker);
const icons = [];
for (const width of [192, 512]) {
  const src = 'icon-' + width + '.png';
  await sharp('public/mark.svg', { density: 1200 })
    .resize(width, width)
    .flatten({ background: '#18191c' })
    .png()
    .toFile(join(out, src));
  icons.push({ src, sizes: width + 'x' + width, type: 'image/png' });
}
await writeFile(
  join(out, 'manifest.webmanifest'),
  JSON.stringify({
    name: 'Sitterlight',
    short_name: 'Sitterlight',
    id: './',
    start_url: './',
    scope: './',
    display: 'standalone',
    theme_color: '#18191c',
    background_color: '#18191c',
    icons,
  }),
);
const notices = execFileSync('node', ['scripts/notices.mjs', 'Cargo.toml', 'wasm32-unknown-unknown'], {
  maxBuffer: 16 * 1024 * 1024,
});
await writeFile(
  join(out, 'notices.txt'),
  Buffer.concat([notices, await readFile('node_modules/@fontsource-variable/inter/LICENSE')]),
);
const assets = [];
for (const item of (await readdir(out, { recursive: true, withFileTypes: true })).sort((a, b) =>
  a.name.localeCompare(b.name, 'en'),
)) {
  if (!item.isFile() || item.name === 'sw.js') continue;
  const path = join(item.parentPath, item.name);
  const url = path.slice(out.length + 1).replaceAll('\\', '/');
  hash.update(url).update(await readFile(path));
  assets.push(url === 'index.html' ? './' : url);
}
if (!assets.some((name) => name.endsWith('.wasm'))) throw Error('No wasm in build output');
await writeFile(
  join(out, 'sw.js'),
  'const VERSION=' +
    JSON.stringify(hash.digest('hex')) +
    ';const ASSETS=' +
    JSON.stringify(assets) +
    ';\n' +
    worker,
);
