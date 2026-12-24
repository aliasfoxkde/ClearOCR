# ClearOCR Website

This directory contains the static GitHub Pages site.

## Structure

- `index.html`: public landing page.
- `assets/site.css`: responsive site styling.
- `assets/favicon.svg`: site icon.
- `docs/index.html`: documentation hub linking to maintained technical references.
- `app/`: generated GitHub Pages build output for the TypeScript/Vite application shell. Edit `web/app/`, then run `npm run build`; the shell has no OCR or PDF execution yet.
- `.nojekyll`: prevents Jekyll processing of the static artifact.

## Deployment

The workflow at `.github/workflows/pages.yml` runs `npm ci` and `npm run build`, then uploads this directory and deploys it on pushes to `main`.

Before the first deployment, a repository admin must enable Pages and select GitHub Actions:

1. Open repository **Settings**.
2. Select **Pages**.
3. Under **Build and deployment**, set **Source** to **GitHub Actions**.
4. Save the setting.

Expected project site URL: https://aliasfoxkde.github.io/ClearOCR/

The site is public. Do not add private data, secrets, or unlicensed assets here. The web app route is a placeholder until browser integration is implemented and validated.
