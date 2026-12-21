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
// These MIT packages omit the repository license file from the crate archive.
// A changed source revision requires explicit review. See docs/quality.md.
const objcRevisions = new Set([
  '4fc083f1c6d6784577e38b0ee8dbd344481e2fd2',
  '5237cbf081d04ef75a1f6a207b4018e7c1ae7438',
  'e282618be4c3a3b9542957e0c8540e9588472ce8',
]);
const sdkRevisions = new Set([
  'b4167b582b2f75f9a1be75495c41b765344fd03c',
  'd7d2fa23ceaa5e6096c923b081040e5d81b3b9df',
  '8d214f5477365ffcbcbb7de058c86ed9a518efb7',
  '7b1abfd750a2cacaea71d6a56ecfb83cb7de560b',
]);
for (const pkg of packages.filter((pkg) => pkg.source)) {
  const dir = dirname(pkg.manifest_path);
  const names = readdirSync(dir).filter((n) => /^(licen[sc]e|copying|notice|copyright)\b/i.test(n));
  const paths = names.map((n) => join(dir, n)).filter((n) => statSync(n).isFile());
  if (pkg.license_file) paths.push(join(dir, pkg.license_file));
  if (!paths.length && pkg.license === 'MIT') {
    const revision = JSON.parse(text(join(dir, '.cargo_vcs_info.json'))).git.sha1;
    const objc = pkg.repository === 'https://github.com/madsmtm/objc2';
    const dispatch = pkg.name === 'dispatch' && revision === '82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748';
    if (dispatch || (objc && (objcRevisions.has(revision) || sdkRevisions.has(revision)))) {
      paths.push(new URL('../../scripts/licenses/objc2-MIT.txt', import.meta.url));
      if (sdkRevisions.has(revision))
        paths.push(new URL('../../scripts/licenses/objc2-SDK.md', import.meta.url));
    }
  }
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
