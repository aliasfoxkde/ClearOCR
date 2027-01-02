import { createHash } from "node:crypto";
import { join, relative, sep } from "node:path";
import { resolve } from "node:path";
import { cpSync, copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { defineConfig } from "vite";

const pdfjsAssets = ["cmaps", "standard_fonts", "wasm"];

function listFilesRecursive(directory: string, base: string): string[] {
  const results: string[] = [];
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const absolute = join(directory, entry.name);
    if (entry.isDirectory()) {
      results.push(...listFilesRecursive(absolute, base));
    } else {
      results.push(relative(base, absolute).split(sep).join("/"));
    }
  }
  return results;
}

// The app shell is precached at install; PDF.js cmaps/standard fonts/wasm are
// large, numerous and loaded on demand, so they are cached by the service
// worker's cache-first fetch handler instead of being precached.
function isPrecacheCandidate(path: string): boolean {
  if (path.endsWith(".map")) return false;
  if (path === "sw.js") return false;
  if (path.startsWith("assets/pdfjs/")) return false;
  // The ONNX Runtime wasm binary is large and only needed by the optional
  // neural engine; the service worker's cache-first handler serves it on
  // demand instead of precaching it with the app shell.
  if (path.startsWith("assets/ort/")) return false;
  // The PaddleOCR.js neural stack is ~51 MB (SDK worker, SDK dist chunk,
  // ONNX Runtime JS bundle and its hashed wasm) and is pulled in only by the
  // dynamic import() in neural-engine.ts. Precaching it would force every
  // visitor to download the optional neural engine with the app shell; the
  // cache-first fetch handler caches these chunks on first neural use instead.
  if (path.startsWith("assets/worker-entry-")) return false;
  if (path.startsWith("assets/dist-")) return false;
  if (path.startsWith("assets/ort.bundle.min-")) return false;
  if (path.startsWith("assets/ort-wasm-simd-threaded.jsep-")) return false;
  return true;
}

function clearocrPwa() {
  return {
    name: "clearocr-pwa",
    writeBundle() {
      const outputRoot = resolve(import.meta.dirname, "site/app");
      const precache = listFilesRecursive(outputRoot, outputRoot)
        .filter(isPrecacheCandidate)
        .sort();
      // The build id is a hash of the precached asset URLs, so any change to
      // the app shell produces a new cache name and the previous cache is
      // removed when the new service worker activates.
      const buildId = createHash("sha256").update(precache.join("\n")).digest("hex").slice(0, 12);
      const swPath = join(outputRoot, "sw.js");
      const template = readFileSync(swPath, "utf8");
      // Replace only the code occurrence of the placeholder, not the one in
      // the /* global */ lint declaration comment above it.
      const rendered = template
        .replace("__CLEAROCR_BUILD_ID__", buildId)
        .replace("const PRECACHE = __CLEAROCR_PRECACHE__;", `const PRECACHE = ${JSON.stringify(precache)};`);
      writeFileSync(swPath, rendered);
    },
  };
}

// The neural engine runs ONNX Runtime Web inside the PaddleOCR.js worker.
// The SDK's inlined runtime is the JSPI ("jsep") build: its Emscripten glue
// imports ort-wasm-simd-threaded.jsep.mjs and instantiates
// ort-wasm-simd-threaded.jsep.wasm, resolved against the wasmPaths the app
// sets (assets/ort/). Copy both so the worker resolves them same-origin and
// no CDN is ever contacted (local-only). The non-jsep binary is never
// requested by the SDK worker and has incompatible exports, so it is not
// copied.
function copyOrtAssets() {
  return {
    name: "clearocr-copy-ort-assets",
    writeBundle() {
      const packageRoot = resolve(import.meta.dirname, "node_modules/onnxruntime-web/dist");
      const outputRoot = resolve(import.meta.dirname, "site/app/assets/ort");
      mkdirSync(outputRoot, { recursive: true });
      for (const file of ["ort-wasm-simd-threaded.jsep.mjs", "ort-wasm-simd-threaded.jsep.wasm"]) {
        copyFileSync(resolve(packageRoot, file), resolve(outputRoot, file));
      }
    },
  };
}

function copyPdfjsAssets() {
  return {
    name: "clearocr-copy-pdfjs-assets",
    writeBundle() {
      const packageRoot = resolve(import.meta.dirname, "node_modules/pdfjs-dist");
      const outputRoot = resolve(import.meta.dirname, "site/app/assets/pdfjs");
      const siteAssets = resolve(import.meta.dirname, "site/assets");
      mkdirSync(outputRoot, { recursive: true });
      mkdirSync(siteAssets, { recursive: true });
      copyFileSync(resolve(import.meta.dirname, "web/shared/site-chrome.js"), resolve(siteAssets, "site-chrome.js"));
      copyFileSync(resolve(packageRoot, "LICENSE"), resolve(outputRoot, "LICENSE"));
      for (const asset of pdfjsAssets) {
        cpSync(resolve(packageRoot, asset), resolve(outputRoot, asset), { recursive: true });
      }
      normalizeLicenseWhitespace(outputRoot);
    },
  };
}

function normalizeLicenseWhitespace(directory: string): void {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = resolve(directory, entry.name);
    if (entry.isDirectory()) normalizeLicenseWhitespace(path);
    else if (entry.isFile() && entry.name.startsWith("LICENSE")) {
      const text = readFileSync(path, "utf8");
      writeFileSync(path, text.replace(/[ \t]+$/gm, ""));
    }
  }
}

export default defineConfig({
  root: resolve(import.meta.dirname, "web/app"),
  base: "/ClearOCR/app/",
  build: {
    outDir: resolve(import.meta.dirname, "site/app"),
    emptyOutDir: true,
    sourcemap: true,
    target: "es2022",
  },
  plugins: [copyPdfjsAssets(), copyOrtAssets(), clearocrPwa()],
});
