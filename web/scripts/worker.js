const scope = self.registration.scope;
const prefix = 'sitterlight:' + encodeURIComponent(scope) + ':';
const name = prefix + VERSION;
const urls = ASSETS.map((asset) => new URL(asset, scope).href);

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(name).then((cache) => cache.addAll(urls.map((url) => new Request(url, { cache: 'reload' })))),
  );
});
// Older open tabs keep their worker and assets until they close.
self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys())
        if (key.startsWith(prefix) && key !== name) await caches.delete(key);
      await self.clients.claim();
    })(),
  );
});
self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET') return;
  let url = event.request.url;
  if (event.request.mode === 'navigate') {
    const address = new URL(url);
    address.search = '';
    if ([scope, scope + 'index.html'].includes(address.href)) url = scope;
  }
  if (!urls.includes(url)) return;
  event.respondWith(
    caches.open(name).then(async (cache) => (await cache.match(url)) ?? fetch(event.request)),
  );
});
