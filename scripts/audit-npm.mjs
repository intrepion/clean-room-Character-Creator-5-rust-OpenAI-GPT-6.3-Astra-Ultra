import { readFileSync } from 'node:fs';

const common = new Set([
  'MIT', 'Apache-2.0', 'ISC', 'BSD-2-Clause', 'BSD-3-Clause', '0BSD', 'BlueOak-1.0.0', 'CC0-1.0',
]);

// Font distributed with its license and native build dependencies absent from dist.
const scoped = new Map([
  ['OFL-1.1', /^@fontsource-variable\/inter$/],
  ['MPL-2.0', /^lightningcss(?:-(?:android|darwin|freebsd|linux|win32)-[a-z0-9-]+)?$/],
  ['LGPL-3.0-or-later', /^@img\/sharp-libvips-(?:darwin|linux|linuxmusl)-[a-z0-9]+$/],
  ['Apache-2.0 AND LGPL-3.0-or-later', /^@img\/sharp-win32-(?:arm64|ia32|x64)$/],
  ['Apache-2.0 AND LGPL-3.0-or-later AND MIT', /^@img\/sharp-wasm32$/],
]);

export function verify(packages) {
  const inventory = [];
  for (const [location, pkg] of Object.entries(packages)) {
    if (!location) continue;
    const name = location.split('node_modules/').at(-1);
    if (!common.has(pkg.license) && !scoped.get(pkg.license)?.test(name)) {
      throw Error(`Review license for ${name} ${pkg.version} (${pkg.license ?? 'unknown'})`);
    }
    inventory.push([name, pkg.version, pkg.license]);
  }
  if (!inventory.length) throw Error('Empty inventory');
  return inventory;
}

if (import.meta.main) {
  const lock = JSON.parse(readFileSync(process.argv[2], 'utf8'));
  console.log(JSON.stringify(verify(lock.packages), null, 2));
}
