const CACHE_NAME = 'habit-rust-__BUILD_ID__';
const BASE_PREFIX = '__BASE_PREFIX__';
const PRECACHE_URLS = __PRECACHE_URLS__;

importScripts('./push-sw.js');

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE_NAME)
      .then((cache) => cache.addAll(PRECACHE_URLS).catch(() => undefined))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k))
        )
      )
      .then(() => self.clients.claim())
  );
});

self.addEventListener('message', (event) => {
  if (event.data && event.data.type === 'SKIP_WAITING') {
    self.skipWaiting();
  }
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);
  if (url.hostname.endsWith('.supabase.co')) return;
  if (url.pathname.endsWith('/build-id.json')) return;
  if (url.origin !== self.location.origin) return;

  if (req.mode === 'navigate') {
    const shellUrl = `${BASE_PREFIX}/index.html`;
    event.respondWith(
      fetch(shellUrl, { cache: 'no-cache' })
        .then((res) => {
          if (res && res.ok) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(shellUrl, clone));
            return res;
          }
          return caches.match(shellUrl).then((cached) => cached || res);
        })
        .catch(() => caches.match(shellUrl).then((cached) => cached || caches.match(`${BASE_PREFIX}/`)))
    );
    return;
  }

  const isHashed = /\.[a-f0-9]{16}\.(js|css|wasm)$|-[a-f0-9]{16}(_bg)?\.(js|css|wasm)$|\.woff2$/.test(url.pathname);
  if (isHashed) {
    event.respondWith(
      caches.match(req).then((cached) => {
        if (cached) return cached;
        return fetch(req).then((res) => {
          if (res && res.ok) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(req, clone));
          }
          return res;
        });
      })
    );
    return;
  }

  event.respondWith(
    fetch(req)
      .then((res) => {
        if (res && res.ok) {
          const clone = res.clone();
          caches.open(CACHE_NAME).then((c) => c.put(req, clone));
        }
        return res;
      })
      .catch(() => caches.match(req))
  );
});
