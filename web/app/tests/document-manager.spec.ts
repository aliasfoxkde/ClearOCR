import { expect, test } from "@playwright/test";

test("opts into a local Markdown library, edits documents, and restores prior versions", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.getByRole("button", { name: "New document" }).click();

  await page.getByRole("textbox", { name: "Document title" }).fill("Office meeting notes");
  const editor = page.getByLabel("Markdown text");
  await editor.fill("# Review notes\n\n**Ready for review**\n\n- Confirm local storage\n- Keep the source unchanged");
  await page.locator("#tag-input").fill("meeting notes");
  await page.getByRole("button", { name: "Add tag" }).click();
  await editor.fill("# Review notes\n\n**Ready for review**\n\n- Confirm local storage\n- Keep the source unchanged");
  await expect(page.locator("#markdown-preview-content strong")).toHaveText("Ready for review");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.getByRole("button", { name: /Office meeting notes/ })).toBeVisible();

  await editor.fill("# Updated notes\n\nSaved as a second version.");
  await page.getByRole("button", { name: "Save document" }).click();
  await page.getByRole("button", { name: "History" }).first().click();
  await expect(page.locator(".history-excerpt").filter({ hasText: "Updated notes" })).toBeVisible();
  await page.getByRole("button", { name: "Restore this version" }).click();
  await expect(page.locator("#markdown-editor")).toHaveValue(/Review notes/);
  await expect(page.locator("#document-tags li")).toHaveText(["meeting notes×"]);

  await page.reload();
  await page.getByRole("button", { name: "Studio" }).first().click();
  await expect(page.getByRole("button", { name: /Office meeting notes/ })).toBeVisible();
});

test("classifies from a filename and saves searchable Studio tags", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const sharedNavigation = page.locator("clearocr-site-nav");
  const projectNavigation = sharedNavigation.getByRole("navigation", { name: "Project navigation" });
  await expect(projectNavigation.getByRole("link", { name: "Home" })).toHaveAttribute("href", "../");
  await expect(projectNavigation.getByRole("link", { name: "Docs" })).toHaveAttribute("href", "../docs/");
  await expect(projectNavigation.getByRole("link", { name: "GitHub" })).toHaveAttribute("href", "https://github.com/aliasfoxkde/ClearOCR");
  const sharedFooter = page.locator("clearocr-site-footer");
  await expect(sharedFooter.getByRole("link", { name: "Documentation" })).toHaveAttribute("href", "../docs/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.locator("#markdown-import").setInputFiles({
    name: "invoice_july_2026.md",
    mimeType: "text/markdown",
    buffer: Buffer.from("# July invoice\n\nImported locally."),
  });
  await expect(page.getByRole("textbox", { name: "Document title" })).toHaveValue("invoice july 2026");
  await expect(page.locator("#document-category")).toHaveValue("Invoice");
  await expect(page.locator("#filename-label")).toContainText("invoice_july_2026.md");
  await page.locator("#document-category").selectOption("Receipt");
  await page.locator("#tag-input").fill("client finance");
  await page.locator("#tag-input").press("Enter");
  await expect(page.locator("#document-tags li")).toHaveText(["client finance×"]);
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#document-category")).toHaveValue("Receipt");
  await page.locator("#document-search").fill("finance");
  await expect(page.getByRole("button", { name: /invoice july 2026/ })).toBeVisible();
  await page.reload();
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: /invoice july 2026/ }).click();
  await expect(page.locator("#document-tags li")).toHaveText(["client finance×"]);
  await expect(page.locator("#category-origin")).toHaveText("Set by you");
  await expect(page.locator("#created-at")).not.toHaveText("Not saved yet");
});

test("stores filename-only source references without creating OCR text", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.locator("#source-reference-input").setInputFiles({
    name: "receipt_2026.pdf",
    mimeType: "application/pdf",
    buffer: Buffer.from("synthetic source bytes"),
  });
  await expect(page.getByRole("textbox", { name: "Document title" })).toHaveValue("receipt 2026");
  await expect(page.locator("#document-category")).toHaveValue("Receipt");
  await expect(page.locator("#markdown-editor")).toHaveValue(/filename-only source reference/);
  await expect(page.locator("#markdown-editor")).not.toHaveValue(/synthetic source bytes/);
});
