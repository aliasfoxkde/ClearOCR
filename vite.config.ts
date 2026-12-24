import { resolve } from "node:path";
import { cpSync, copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { defineConfig } from "vite";

const pdfjsAssets = ["cmaps", "standard_fonts", "wasm"];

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
  plugins: [copyPdfjsAssets()],
});
