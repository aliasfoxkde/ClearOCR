import assert from "node:assert/strict";
import { access, readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";

const outputDirectory = resolve("site/app");
const html = await readFile(resolve(outputDirectory, "index.html"), "utf8");
const entries = await readdir(outputDirectory, { withFileTypes: true });
const assets = entries.find((entry) => entry.isDirectory() && entry.name === "assets");
assert.ok(assets, "Vite should emit an asset directory");
assert.match(html, /\/ClearOCR\/app\/assets\/[^" ]+\.js/, "HTML must point to an app-subpath JavaScript bundle");
assert.match(html, /\/ClearOCR\/app\/assets\/[^" ]+\.css/, "HTML must point to an app-subpath stylesheet");
assert.doesNotMatch(html, /https?:\/\/(?:cdn\.|unpkg\.com|jsdelivr\.net)/i, "The app shell must not depend on a CDN");
const pdfjsAssets = [
  "assets/pdfjs/LICENSE",
  "assets/pdfjs/cmaps/LICENSE",
  "assets/pdfjs/standard_fonts/LICENSE_FOXIT",
  "assets/pdfjs/standard_fonts/LICENSE_LIBERATION",
  "assets/pdfjs/wasm/LICENSE_PDFJS_OPENJPEG",
  "assets/pdfjs/wasm/openjpeg.wasm",
];
for (const asset of pdfjsAssets) await access(resolve(outputDirectory, asset));
const assetNames = new Set((await readdir(resolve(outputDirectory, "assets"))).map((entry) => entry));
assert.ok([...assetNames].some((name) => /^pdf\.worker\.min-.*\.mjs$/.test(name)), "PDF.js parser worker must be self-hosted");
assert.ok([...assetNames].some((name) => /^pdf\.renderer\.min-.*\.mjs$/.test(name)), "PDF.js renderer worker must be self-hosted");
console.log("Web build paths and self-hosted PDF.js runtime assets verified for /ClearOCR/app/.");
