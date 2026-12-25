/*
 * ClearOCR app-shell service worker.
 *
 * The two `__CLEAROCR_*__` placeholders below are replaced at build time by
 * the `clearocr-pwa` Vite plugin (see vite.config.ts). The build id is a hash
 * of the precached asset URLs, so any change to the app shell produces a new
 * cache name and the previous cache is removed on activation.
 *
 * Caching policy:
 *  - App-shell assets (index.html, JS/CSS bundles, OCR worker, WASM engine,
 *    PDF.js workers, manifest, icons) are precached at install.
 *  - Navigation requests are network-first with an offline fallback to the
 *    cached shell, so a reload works without a network connection.
 *  - Other same-origin GETs under the app scope are cache-first with a network
 *    fallback; successful responses are stored so PDF.js cmaps/fonts/wasm are
 *    cached on demand after first use.
 *  - Cross-origin requests, non-GET requests and blob:/data: URLs are never
 *    intercepted or cached. User documents are processed locally and are never
 *    sent through the network, so no document content can enter a cache.
 *
 * Activation is deliberately conservative: the worker does not call
 * skipWaiting() on install, so an update never silently replaces a page that
 * has an active OCR job. The page shows an update notice and the user opts in
 * via the "clearocr-skip-waiting" message, which triggers skipWaiting + claim.
 */
"use strict";

/* global __CLEAROCR_PRECACHE__ */
// The build-time placeholder above is replaced with a JSON array of precache
// URLs by the `clearocr-pwa` Vite plugin (see vite.config.ts). The declaration
// keeps the template lint-clean before substitution.

const BUILD_ID = "d7adce83e8b0";
const CACHE_NAME = "clearocr-app-" + BUILD_ID;
const PRECACHE = ["assets/clearocr_wasm_bg-DA3M5is7.wasm","assets/favicon-C9VM-oZh.svg","assets/index-BT_semPG.js","assets/index-BvM2v70U.css","assets/ocr-worker-DRfbeg0S.js","assets/pdf.renderer.min-BblVeTCm.mjs","assets/pdf.worker.min-CIqJB0yW.mjs","favicon.svg","index.html","manifest.webmanifest"];
const APP_BASE = new URL("./", self.location).href;

function isAppScopeUrl(url) {
  return url.origin === self.location.origin && url.href.startsWith(APP_BASE);
}

function isCacheableRequest(request, url) {
  if (request.method !== "GET") return false;
  if (url.protocol !== "http:" && url.protocol !== "https:") return false;
  return isAppScopeUrl(url);
}

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE_NAME);
      await cache.addAll(PRECACHE.map((path) => new URL(path, APP_BASE).href));
      // Do not skipWaiting() here: an update must not replace a page with an
      // active job without the user opting in.
    })(),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(
        keys
          .filter((key) => key.startsWith("clearocr-app-") && key !== CACHE_NAME)
          .map((key) => caches.delete(key)),
      );
      await self.clients.claim();
    })(),
  );
});

self.addEventListener("message", (event) => {
  const data = event.data;
  if (!data || data.type !== "clearocr-skip-waiting") return;
  event.waitUntil(
    (async () => {
      await self.skipWaiting();
      await self.clients.claim();
    })(),
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  let url;
  try {
    url = new URL(request.url);
  } catch {
    return;
  }
  if (!isCacheableRequest(request, url)) return;

  if (request.mode === "navigate") {
    event.respondWith(
      (async () => {
        try {
          const response = await fetch(request);
          const cache = await caches.open(CACHE_NAME);
          cache.put(request, response.clone());
          return response;
        } catch {
          const cached =
            (await caches.match(request)) ||
            (await caches.match(new URL("index.html", APP_BASE).href));
          return (
            cached ||
            new Response("ClearOCR is offline. Reconnect to load the workspace.", {
              status: 503,
              headers: { "Content-Type": "text/plain; charset=utf-8" },
            })
          );
        }
      })(),
    );
    return;
  }

  event.respondWith(
    (async () => {
      const cached = await caches.match(request);
      if (cached) return cached;
      const response = await fetch(request);
      if (response.ok && response.type === "basic") {
        const cache = await caches.open(CACHE_NAME);
        cache.put(request, response.clone());
      }
      return response;
    })(),
  );
});