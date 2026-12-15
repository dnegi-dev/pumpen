// Service worker: caching and update logic only. No imports, no domain logic (ADR 0001).
// All paths are relative to the worker's scope, so it works under any sub-path.
// The Pages workflow stamps the cache name below as pumpen-<short commit> in dist/sw.js, so every
// deploy has different bytes and browsers install the new worker. Older caches are deleted on
// activate.
const CACHE = "pumpen-dev";

self.addEventListener("install", (event) => {
  // No skipWaiting here: a new worker waits until the page sends "skip-waiting".
  event.waitUntil(precache());
});

// Cache the shell and every file the shell names (hashed js, wasm, css, icons).
async function precache() {
  const cache = await caches.open(CACHE);
  const shell = await fetch("./", { cache: "reload" });
  const html = await shell.clone().text();
  // The ZXing files are loaded lazily on the first scan, so the shell does not name them: list them
  // here so scanning works offline (task #120).
  const urls = new Set([
    "./",
    "manifest.webmanifest",
    "icons/icon-192.png",
    "icons/icon-512.png",
    "zxing/zxing_reader.iife.js",
    "zxing/zxing_reader.wasm",
  ]);
  for (const m of html.matchAll(/(?:href|src)="([^"#]+)"|'([^']+\.(?:js|wasm))'/g)) {
    urls.add(m[1] || m[2]);
  }
  await cache.put("./", shell);
  await Promise.all(
    [...urls]
      .filter((u) => u !== "./")
      .map((u) => new URL(u, self.registration.scope))
      .filter((u) => u.origin === self.location.origin)
      .map((u) => cache.add(u.href).catch(() => {})),
  );
}

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("message", (event) => {
  if (event.data === "skip-waiting") self.skipWaiting();
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET" || new URL(req.url).origin !== self.location.origin) return;
  event.respondWith(
    caches.open(CACHE).then(async (cache) => {
      const hit = await cache.match(req, { ignoreSearch: true });
      if (hit) return hit;
      try {
        const res = await fetch(req);
        if (res.ok) cache.put(req, res.clone());
        return res;
      } catch (err) {
        if (req.mode === "navigate") {
          const shell = await cache.match("./");
          if (shell) return shell;
        }
        throw err;
      }
    }),
  );
});
