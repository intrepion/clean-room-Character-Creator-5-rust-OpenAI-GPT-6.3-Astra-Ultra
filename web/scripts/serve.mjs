import { createServer } from 'node:http';
import { readFile, readdir } from 'node:fs/promises';
import { extname } from 'node:path';
const base = process.env.BASE_PATH || '/';
export async function preview(dir, port) {
  const files = new Set((await readdir(dir, { recursive: true })).map((name) => name.replaceAll('\\', '/')));
  const types = {
    '.html': 'text/html;charset=utf-8',
    '.wasm': 'application/wasm',
    '.js': 'text/javascript',
    '.css': 'text/css',
    '.webmanifest': 'application/manifest+json',
    '.svg': 'image/svg+xml',
    '.woff2': 'font/woff2',
    '.png': 'image/png',
  };
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, 'http://127.0.0.1').pathname;
    const file = url.slice(base.length) || 'index.html';
    if (url.startsWith(base) && files.has(file)) {
      try {
        const body = await readFile(dir + '/' + file);
        res.writeHead(200, {
          'content-type': types[extname(file)] || 'text/plain',
          'cache-control': 'no-cache',
        });
        res.end(body);
        return;
      } catch {}
    }
    res.writeHead(404);
    res.end();
  });
  return await new Promise((resolve, reject) => {
    server.on('error', reject);
    server.listen(port, '127.0.0.1', () => resolve(server));
  });
}
if (import.meta.main) await preview('dist', 4392);
