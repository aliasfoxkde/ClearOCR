import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig({
  root: resolve(import.meta.dirname, "web/app"),
  base: "/ClearOCR/app/",
  build: {
    outDir: resolve(import.meta.dirname, "site/app"),
    emptyOutDir: true,
    sourcemap: true,
    target: "es2022",
  },
});
