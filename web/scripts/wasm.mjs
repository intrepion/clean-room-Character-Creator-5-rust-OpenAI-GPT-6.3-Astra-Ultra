import { existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';

const target = 'wasm32-unknown-unknown';
const file = process.platform === 'win32' ? 'wasm-bindgen.exe' : 'wasm-bindgen';
const local = resolve('target/tools/bin', file);
const cli = existsSync(local) ? local : file;
const expected = 'wasm-bindgen 0.2.130';
if (execFileSync(cli, ['--version'], { encoding: 'utf8' }).trim() !== expected) {
  throw new Error('Install ' + expected + ' as documented in docs/web.md');
}
const env = { ...process.env, CARGO_TARGET_DIR: resolve('target') };
execFileSync('cargo', ['build', '--locked', '--target', target, '--release'], { stdio: 'inherit', env });
execFileSync(
  cli,
  [
    '--target',
    'web',
    '--out-dir',
    'src/bindings',
    '--out-name',
    'studio',
    'target/' + target + '/release/sitterlight_web.wasm',
  ],
  { stdio: 'inherit' },
);
