import js from "@eslint/js";
import globals from "globals";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["site/app/**", "node_modules/**"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ["web/app/**/*.ts"],
    languageOptions: { globals: globals.browser },
  },
  {
    // The service worker template is plain JS under web/app/public; it runs in
    // a ServiceWorkerGlobalScope, so it needs the service-worker globals.
    files: ["web/app/public/sw.js"],
    languageOptions: { globals: { ...globals.browser, ...globals.serviceworker } },
  },
  {
    files: ["vite.config.ts", "scripts/**/*.mjs"],
    languageOptions: { globals: globals.node },
  },
);
