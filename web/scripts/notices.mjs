// Package third-party notices from the same locked graph used for the binary.
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { readFileSync, readdirSync, statSync } from 'node:fs';
const [manifest, target] = process.argv.slice(2);
if (!manifest || !target) throw Error('Provide a Cargo manifest and target triple');
const args = [
  'metadata',
  '--format-version=1',
  '--locked',
  '--offline',
  '--manifest-path',
  manifest,
  '--filter-platform',
  target,
];
const { packages } = JSON.parse(execFileSync('cargo', args, { maxBuffer: 32 * 1024 * 1024 }));
const text = (file) => readFileSync(file, 'utf8');
console.log(text(new URL('../../LICENSE', import.meta.url)));
const notices = new Map();
const apache = join(dirname(packages.find((pkg) => pkg.name === 'serde').manifest_path), 'LICENSE-APACHE');
for (const pkg of packages.filter((pkg) => pkg.source)) {
  const dir = dirname(pkg.manifest_path);
  const names = readdirSync(dir).filter((n) => /^(licen[sc]e|copying|notice|copyright)\b/i.test(n));
  const paths = names.map((n) => join(dir, n)).filter((n) => statSync(n).isFile());
  if (pkg.license_file) paths.push(join(dir, pkg.license_file));
  if (!paths.length) {
    if (!pkg.license?.includes('Apache-2.0')) throw Error('Review license for ' + pkg.name);
    paths.push(apache);
  }
  const id = pkg.name + ' ' + pkg.version;
  console.log(
    id,
    pkg.license,
    pkg.repository || 'https://crates.io/crates/' + pkg.name,
    pkg.authors.join(', '),
  );
  for (const file of paths) {
    const body = text(file).trim();
    if (!notices.has(body)) notices.set(body, new Set());
    notices.get(body).add(id);
  }
}
for (const [body, crates] of notices) console.log('\n' + [...crates].join(', ') + '\n\n' + body + '\n');
