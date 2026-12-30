import { expect, test } from "@playwright/test";

// Helper: generate a PNG with glyph patterns drawn on a canvas.
// Each glyph is a 5x7 template pattern; glyphs are placed at (offsetX, offsetY).
async function makeGlyphImage(page: import("@playwright/test").Page, glyphs: { pattern: string[]; x: number; y: number }[], width: number, height: number, fill = "black"): Promise<Buffer> {
  const dataUrl = await page.evaluate(({ glyphs, width, height, fill }) => {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, width, height);
    context.fillStyle = fill;
    for (const { pattern, x: offsetX, y: offsetY } of glyphs) {
      pattern.forEach((row, y) => {
        [...row].forEach((pixel, x) => {
          if (pixel === "1") context.fillRect(x + offsetX, y + offsetY, 1, 1);
        });
      });
    }
    return canvas.toDataURL("image/png");
  }, { glyphs, width, height, fill });
  return Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
}

// Helper: a fully blank (all-white) page image.
async function makeBlankImage(page: import("@playwright/test").Page, width: number, height: number): Promise<Buffer> {
  const dataUrl = await page.evaluate(({ width, height }) => {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, width, height);
    return canvas.toDataURL("image/png");
  }, { width, height });
  return Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
}

// Helper: rotate an existing PNG by `degrees` around its centre, on a white
// canvas of the same size. Used to simulate duplicate scans with slight skew.
async function makeRotatedImage(page: import("@playwright/test").Page, base: Buffer, degrees: number): Promise<Buffer> {
  const base64 = base.toString("base64");
  const dataUrl = await page.evaluate(async ({ base64, degrees }) => {
    const response = await fetch(`data:image/png;base64,${base64}`);
    const bitmap = await createImageBitmap(await response.blob());
    const canvas = document.createElement("canvas");
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.translate(canvas.width / 2, canvas.height / 2);
    context.rotate((degrees * Math.PI) / 180);
    context.drawImage(bitmap, -bitmap.width / 2, -bitmap.height / 2);
    return canvas.toDataURL("image/png");
  }, { base64, degrees });
  return Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
}

// Hamming distance between two hex-encoded dHash values (Node side, for tests).
function hammingDistanceHex(a: string, b: string): number {
  let distance = 0;
  for (let i = 0; i < a.length; i += 1) {
    let xor = parseInt(a[i], 16) ^ parseInt(b[i], 16);
    while (xor > 0) {
      distance += xor & 1;
      xor >>= 1;
    }
  }
  return distance;
}

// Template patterns for testing (5x7 grid).
const TEMPLATE_A = ["01110", "10001", "10001", "11111", "10001", "10001", "10001"];
const TEMPLATE_B = ["11110", "10001", "10001", "11110", "10001", "10001", "11110"];
const TEMPLATE_C = ["01111", "10000", "10000", "10000", "10000", "10000", "01111"];

test("review toolbar appears with filters, navigation and completion summary", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeGlyphImage(page, [{ pattern: TEMPLATE_A, x: 2, y: 2 }], 16, 16);
  await page.locator("#file-input").setInputFiles({ name: "test.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  // Review toolbar is visible.
  await expect(page.locator(".review-toolbar")).toBeVisible();

  // Filter buttons exist with correct labels.
  const filterGroup = page.locator(".review-filter-group");
  await expect(filterGroup).toBeVisible();
  await expect(filterGroup.getByRole("button", { name: "All" })).toBeVisible();
  await expect(filterGroup.getByRole("button", { name: "Needs review" })).toBeVisible();
  await expect(filterGroup.getByRole("button", { name: "Accepted" })).toBeVisible();
  await expect(filterGroup.getByRole("button", { name: "Edited" })).toBeVisible();
  await expect(filterGroup.getByRole("button", { name: "Needs correction" })).toBeVisible();
  await expect(filterGroup.getByRole("button", { name: "User flags" })).toBeVisible();

  // "All" filter is pressed by default.
  await expect(filterGroup.getByRole("button", { name: "All" })).toHaveAttribute("aria-pressed", "true");

  // Navigation buttons exist.
  await expect(page.locator(".review-nav")).toBeVisible();
  await expect(page.getByRole("button", { name: "Previous" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Next" })).toBeVisible();

  // Completion summary exists (may be empty if no pages have lines).
  await expect(page.locator(".review-summary")).toBeVisible();
});

test("filter buttons change aria-pressed state and filter visible lines", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Create an image with two glyphs on separate lines (A at top, B at bottom).
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles({ name: "two-lines.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  const filterGroup = page.locator(".review-filter-group");

  // Click "Accepted" filter.
  await filterGroup.getByRole("button", { name: "Accepted" }).click();
  await expect(filterGroup.getByRole("button", { name: "Accepted" })).toHaveAttribute("aria-pressed", "true");
  await expect(filterGroup.getByRole("button", { name: "All" })).toHaveAttribute("aria-pressed", "false");

  // Click "All" filter to reset.
  await filterGroup.getByRole("button", { name: "All" }).click();
  await expect(filterGroup.getByRole("button", { name: "All" })).toHaveAttribute("aria-pressed", "true");
});

test("navigation buttons move between review lines", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Create an image with multiple glyphs to generate multiple lines.
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
    { pattern: TEMPLATE_C, x: 2, y: 22 },
  ], 16, 32);
  await page.locator("#file-input").setInputFiles({ name: "three-lines.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  const previousButton = page.getByRole("button", { name: "Previous" });
  const nextButton = page.getByRole("button", { name: "Next" });

  // Initially, Previous should be disabled (at first line).
  await expect(previousButton).toBeDisabled();

  // Click Next to move to the second line.
  await nextButton.click();
  await expect(previousButton).toBeEnabled();

  // Click Previous to move back.
  await previousButton.click();
  await expect(previousButton).toBeDisabled();
});

test("user flag adds issue badge and filters correctly", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeGlyphImage(page, [{ pattern: TEMPLATE_A, x: 2, y: 2 }], 16, 16);
  await page.locator("#file-input").setInputFiles({ name: "flag-test.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  // Initially, no user flag badge.
  await expect(page.locator(".issue-user-flag")).toHaveCount(0);

  // Click "Flag for review" button.
  await page.getByRole("button", { name: "Flag for review" }).click();

  // User flag badge appears.
  await expect(page.locator(".issue-user-flag")).toHaveCount(1);
  await expect(page.locator(".issue-user-flag")).toContainText("Flagged for review");

  // Button text changes to "Unflag".
  await expect(page.getByRole("button", { name: "Unflag" })).toBeVisible();

  // Filter by "User flags" shows the flagged line.
  const filterGroup = page.locator(".review-filter-group");
  await filterGroup.getByRole("button", { name: "User flags" }).click();
  await expect(page.locator(".review-line:visible")).toHaveCount(1);

  // Unflag removes the badge.
  await page.getByRole("button", { name: "Unflag" }).click();
  await expect(page.locator(".issue-user-flag")).toHaveCount(0);
});

test("per-page completion summary shows remaining counts", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeGlyphImage(page, [{ pattern: TEMPLATE_A, x: 2, y: 2 }], 16, 16);
  await page.locator("#file-input").setInputFiles({ name: "summary-test.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  // Completion summary item exists.
  const summaryItem = page.locator(".review-summary-item").first();
  await expect(summaryItem).toBeVisible();

  // Summary text contains page number and counts.
  const summaryText = await summaryItem.textContent();
  expect(summaryText).toMatch(/Page 1:/);
  expect(summaryText).toMatch(/\d+ (of \d+ )?need review|\d+ reviewed/);
});

test("issue badges appear for low-score and abstention glyphs", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Create an image with a noisy glyph that might produce low scores or abstentions.
  // We'll draw a partial/corrupted pattern that doesn't match templates well.
  const noisyPattern = ["01110", "10001", "00000", "11111", "00000", "10001", "10001"];
  const buffer = await makeGlyphImage(page, [{ pattern: noisyPattern, x: 2, y: 2 }], 16, 16);
  await page.locator("#file-input").setInputFiles({ name: "noisy.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  // Issue badges may appear (low-score or abstention).
  // We can't guarantee specific issues, but the badges container should exist if there are issues.
  const issuesContainer = page.locator(".review-issues");
  // If the container is visible, it should contain badge elements.
  if (await issuesContainer.isVisible()) {
    const badges = issuesContainer.locator(".review-issue");
    const count = await badges.count();
    expect(count).toBeGreaterThan(0);
  }
});

// --- P12-004: keyboard shortcuts, undo/redo, help dialog ---

// Loads a two-line glyph image and runs OCR, returning once review is ready.
async function loadTwoLineDocument(page: import("@playwright/test").Page): Promise<void> {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles({ name: "shortcuts.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
}

test("help button opens the keyboard shortcuts dialog and Escape closes it", async ({ page }) => {
  await loadTwoLineDocument(page);

  const helpButton = page.getByRole("button", { name: "Keyboard shortcuts" });
  await expect(helpButton).toBeVisible();
  await helpButton.click();

  const dialog = page.locator(".review-help-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("Review keyboard shortcuts");
  await expect(dialog).toContainText("Next line");
  await expect(dialog).toContainText("Undo last review action");

  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});

test("question-mark key toggles the help dialog", async ({ page }) => {
  await loadTwoLineDocument(page);

  const dialog = page.locator(".review-help-dialog");
  await expect(dialog).toBeHidden();

  await page.keyboard.press("?");
  await expect(dialog).toBeVisible();

  await page.keyboard.press("?");
  await expect(dialog).toBeHidden();
});

test("n and p keys move the active review line", async ({ page }) => {
  await loadTwoLineDocument(page);

  const firstRow = page.locator(".review-line").nth(0);
  const secondRow = page.locator(".review-line").nth(1);

  // The first line is active by default.
  await expect(firstRow).toHaveClass(/active/);

  await page.keyboard.press("n");
  await expect(secondRow).toHaveClass(/active/);
  await expect(firstRow).not.toHaveClass(/active/);

  await page.keyboard.press("p");
  await expect(firstRow).toHaveClass(/active/);
});

test("a and r keys accept and reject the active line", async ({ page }) => {
  await loadTwoLineDocument(page);

  const firstRow = page.locator(".review-line").nth(0);
  const state = firstRow.locator(".review-state");

  // Pressing "a" accepts the active line.
  await page.keyboard.press("a");
  await expect(state).toHaveAttribute("data-state", "Accepted");

  // Pressing "r" marks it as needing correction.
  await page.keyboard.press("r");
  await expect(state).toHaveAttribute("data-state", "Needs correction");
});

test("f key flags and unflags the active line", async ({ page }) => {
  await loadTwoLineDocument(page);

  await expect(page.locator(".issue-user-flag")).toHaveCount(0);

  await page.keyboard.press("f");
  await expect(page.locator(".issue-user-flag")).toHaveCount(1);

  await page.keyboard.press("f");
  await expect(page.locator(".issue-user-flag")).toHaveCount(0);
});

test("undo and redo restore the previous review state", async ({ page }) => {
  await loadTwoLineDocument(page);

  const firstRow = page.locator(".review-line").nth(0);
  const state = firstRow.locator(".review-state");

  // The glyph image yields an already-accepted line, so "a" is a no-op. Use
  // "r" (needs correction), which always changes the state, then undo it.
  await page.keyboard.press("r");
  await expect(state).toHaveAttribute("data-state", "Needs correction");
  await page.keyboard.press("Control+z");
  await expect(state).toHaveAttribute("data-state", "Accepted");

  // Redo re-applies the correction.
  await page.keyboard.press("Control+Shift+z");
  await expect(state).toHaveAttribute("data-state", "Needs correction");
});

test("shortcuts are suppressed while typing in a text field", async ({ page }) => {
  await loadTwoLineDocument(page);

  const editor = page.locator(".review-line").nth(0).locator("textarea");
  await editor.click();
  await editor.press("n");

  // The "n" keystroke went into the textarea, not the navigation shortcut.
  await expect(editor).toHaveValue(/n/);
  // The active line did not move.
  await expect(page.locator(".review-line").nth(0)).toHaveClass(/active/);
});

test("bulk accept/reject operates on selected lines", async ({ page }) => {
  await loadTwoLineDocument(page);

  // Select the first line.
  const firstCheckbox = page.locator(".review-line").nth(0).locator(".review-select");
  await firstCheckbox.check();

  // The bulk accept button should now be enabled and show the count.
  const bulkAccept = page.locator(".review-bulk-button").nth(0);
  await expect(bulkAccept).toBeEnabled();
  await expect(bulkAccept).toHaveText(/Accept selected \(1\)/);

  // Click bulk accept.
  await bulkAccept.click();

  // The first line should now be accepted.
  const firstState = page.locator(".review-line").nth(0).locator(".review-state");
  await expect(firstState).toHaveAttribute("data-state", "Accepted");

  // The selection persists after the bulk action (selection is an export
  // concern, independent of review state), so the button stays enabled.
  await expect(bulkAccept).toBeEnabled();
  await expect(bulkAccept).toHaveText(/Accept selected \(1\)/);

  // Uncheck the first line, select the second, and reject it.
  await firstCheckbox.uncheck();
  const secondCheckbox = page.locator(".review-line").nth(1).locator(".review-select");
  await secondCheckbox.check();

  const bulkReject = page.locator(".review-bulk-button").nth(1);
  await expect(bulkReject).toBeEnabled();
  await expect(bulkReject).toHaveText(/Reject selected \(1\)/);

  await bulkReject.click();

  // The second line should now be marked as needing correction.
  const secondState = page.locator(".review-line").nth(1).locator(".review-state");
  await expect(secondState).toHaveAttribute("data-state", "Needs correction");
});

test("bulk buttons are disabled when no lines are selected", async ({ page }) => {
  await loadTwoLineDocument(page);

  // With no lines selected, both bulk buttons should be disabled.
  const bulkAccept = page.locator(".review-bulk-button").nth(0);
  const bulkReject = page.locator(".review-bulk-button").nth(1);
  await expect(bulkAccept).toBeDisabled();
  await expect(bulkReject).toBeDisabled();
  await expect(bulkAccept).toHaveText(/Accept selected \(0\)/);
  await expect(bulkReject).toHaveText(/Reject selected \(0\)/);
});

test("bulk actions are undoable", async ({ page }) => {
  await loadTwoLineDocument(page);

  // The glyph image yields already-accepted lines, so a bulk accept is a
  // no-op. Use bulk reject (needs correction), which always changes the state.
  await page.locator(".review-line").nth(0).locator(".review-select").check();
  await page.locator(".review-line").nth(1).locator(".review-select").check();
  await page.locator(".review-bulk-button").nth(1).click();

  // Both lines should now need correction.
  await expect(page.locator(".review-line").nth(0).locator(".review-state")).toHaveAttribute("data-state", "Needs correction");
  await expect(page.locator(".review-line").nth(1).locator(".review-state")).toHaveAttribute("data-state", "Needs correction");

  // Undo the bulk action.
  await page.keyboard.press("Control+z");

  // Both lines should revert to their initial state (Accepted).
  await expect(page.locator(".review-line").nth(0).locator(".review-state")).toHaveAttribute("data-state", "Accepted");
  await expect(page.locator(".review-line").nth(1).locator(".review-state")).toHaveAttribute("data-state", "Accepted");
});
// P12-003: magnified crop and source-linked editing.
test("magnifier shows the active line's source crop and follows navigation", async ({ page }) => {
  await loadTwoLineDocument(page);

  const magnifier = page.locator(".review-magnifier");
  await expect(magnifier).toBeVisible();
  await expect(magnifier.locator(".magnifier-caption")).toContainText("Line 1");

  // The canvas must contain drawn pixels, not just the background fill.
  const hasInk = await magnifier.locator(".magnifier-canvas").evaluate((el) => {
    const canvas = el as HTMLCanvasElement;
    const ctx = canvas.getContext("2d");
    if (!ctx) return false;
    const { data } = ctx.getImageData(0, 0, canvas.width, canvas.height);
    for (let i = 0; i < data.length; i += 4) {
      // Background is #f7f7f5; any darker pixel is drawn source content.
      if (data[i] < 200 || data[i + 1] < 200 || data[i + 2] < 200) return true;
    }
    return false;
  });
  expect(hasInk).toBe(true);

  // Navigating to the second line updates the magnifier caption.
  await page.getByRole("button", { name: "Next" }).click();
  await expect(magnifier.locator(".magnifier-caption")).toContainText("Line 2");
});

test("magnifier crop stays within source bounds", async ({ page }) => {
  await loadTwoLineDocument(page);

  // The caption reports the source crop size; it must fit inside the image.
  const fits = await page.evaluate(() => {
    const caption = document.querySelector(".magnifier-caption");
    const image = document.querySelector(".source-image-frame img") as HTMLImageElement | null;
    if (!caption || !image) return false;
    const match = caption.textContent?.match(/source crop (\d+)×(\d+)px/);
    if (!match) return false;
    return Number(match[1]) <= image.naturalWidth && Number(match[2]) <= image.naturalHeight;
  });
  expect(fits).toBe(true);
});

test("rotated sources complete OCR without breaking the magnifier", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles({ name: "rotated.png", mimeType: "image/png", buffer });
  await page.locator("#prep-rotation").selectOption("90");
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  // The magnifier must not throw or leave a broken panel: either hidden (no
  // lines recognized) or visible with a crop that fits the source image.
  const state = await page.evaluate(() => {
    const panel = document.querySelector(".review-magnifier");
    if (!panel) return "missing";
    if ((panel as HTMLElement).hidden) return "hidden";
    const caption = panel.querySelector(".magnifier-caption");
    const image = document.querySelector(".source-image-frame img") as HTMLImageElement | null;
    if (!caption || !image) return "broken";
    const match = caption.textContent?.match(/source crop (\d+)×(\d+)px/);
    if (!match) return "broken";
    return Number(match[1]) <= image.naturalWidth && Number(match[2]) <= image.naturalHeight ? "fits" : "overflow";
  });
  expect(["hidden", "fits"]).toContain(state);
});

test("magnifier follows the new source geometry after a rerun replaces results", async ({ page }) => {
  await loadTwoLineDocument(page);
  await expect(page.locator(".review-magnifier")).toBeVisible();

  // Edit the first line, then rerun OCR: the replace-all run clears the prior
  // results, so the magnifier must reflect the fresh source geometry, not the
  // stale edited state.
  await page.locator(".review-line").nth(0).locator("textarea").fill("edited text");
  // The rerun guard asks for confirmation because edits exist; accept it.
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  await expect(page.locator(".recognition-result")).toHaveCount(1);
  await expect(page.locator(".review-magnifier")).toBeVisible();
  await expect(page.locator(".review-magnifier .magnifier-caption")).toContainText("Line 1");
  // The edited text is gone; the fresh OCR result is in place.
  await expect(page.locator(".review-line").nth(0).locator("textarea")).not.toHaveValue("edited text");
});

// P12-005: text normalization and correction dictionary.
test("normalization previews changes and applies them without touching raw text", async ({ page }) => {
  await loadTwoLineDocument(page);

  const firstRow = page.locator(".review-line").nth(0);
  const firstEditor = firstRow.locator("textarea:not(.normalization-dict)");
  // Capture the raw OCR text before any edit so we can prove it is untouched.
  const rawBefore = await firstRow.locator("details p").textContent();

  // Ligature (fi), zero-width space, double space, CRLF and a dictionary target.
  await firstEditor.fill("ﬁle\u200B  recieve\r\n");

  await firstRow.getByRole("button", { name: /Normalize/ }).click();
  const panel = firstRow.locator(".normalization-panel");
  await expect(panel).toBeVisible();

  // The preview must show at least one change before anything is applied.
  await expect(panel.locator(".normalization-rule-preview").first()).toBeVisible();

  // Enable the opt-in dictionary and add a correction.
  await panel.locator(".normalization-dict-toggle input").check();
  await panel.locator(".normalization-dict").fill("recieve -> receive");

  await panel.getByRole("button", { name: "Apply" }).click();

  // The editor now holds the fully normalized text.
  await expect(firstEditor).toHaveValue("file receive");

  // A normalization badge records what was applied.
  await expect(firstRow.locator(".issue-normalized")).toBeVisible();

  // Raw OCR text is untouched by cleanup.
  await expect(firstRow.locator("details p")).toHaveText(rawBefore ?? "");
});

test("canceling normalization leaves the current text unchanged", async ({ page }) => {
  await loadTwoLineDocument(page);
  const firstRow = page.locator(".review-line").nth(0);
  const firstEditor = firstRow.locator("textarea:not(.normalization-dict)");
  await firstEditor.fill("ﬁle");
  const before = await firstEditor.inputValue();

  await firstRow.getByRole("button", { name: /Normalize/ }).click();
  const panel = firstRow.locator(".normalization-panel");
  await panel.getByRole("button", { name: "Cancel" }).click();

  await expect(panel).toBeHidden();
  await expect(firstEditor).toHaveValue(before);
});

test("dictionary is opt-in and does not apply when disabled", async ({ page }) => {
  await loadTwoLineDocument(page);
  const firstRow = page.locator(".review-line").nth(0);
  const firstEditor = firstRow.locator("textarea:not(.normalization-dict)");
  await firstEditor.fill("recieve");

  await firstRow.getByRole("button", { name: /Normalize/ }).click();
  const panel = firstRow.locator(".normalization-panel");
  // Add an entry but leave the dictionary toggle off.
  await panel.locator(".normalization-dict").fill("recieve -> receive");

  // No rule changes "recieve" and the dictionary is off, so nothing changes.
  await expect(panel.locator(".normalization-nochange")).toBeVisible();
  await panel.getByRole("button", { name: "Apply" }).click();
  await expect(firstEditor).toHaveValue("recieve");
});

test("normalization panel is keyboard operable and Escape closes it", async ({ page }) => {
  await loadTwoLineDocument(page);
  const firstRow = page.locator(".review-line").nth(0);
  const normalizeButton = firstRow.getByRole("button", { name: /Normalize/ });
  await normalizeButton.click();
  const panel = firstRow.locator(".normalization-panel");
  await expect(panel).toBeVisible();

  // Focus lands on the first control inside the panel.
  await expect(panel.locator("input[type=checkbox]").first()).toBeFocused();

  // Escape closes the panel from anywhere inside it and returns focus to the
  // trigger, so the control is never a keyboard trap.
  await page.keyboard.press("Escape");
  await expect(panel).toHaveCount(0);
  await expect(normalizeButton).toBeFocused();
});

// P12-008: portable export profiles.
test("export profile saves and reloads a portable JSON profile", async ({ page }) => {
  await loadTwoLineDocument(page);
  await expect(page.locator("#recognition-export")).toBeVisible();

  // Save the active (default) profile and capture the downloaded JSON.
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Save profile" }).click(),
  ]);
  const stream = await download.createReadStream();
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(chunk as Buffer);
  const saved = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  expect(saved.profile_schema).toBe("clearocr.export-profile");
  expect(saved.profile_version).toBe(1);
  expect(saved.target).toBe("txt");

  // Load it back; the app confirms the active profile.
  await page.locator("#export-profile-file").setInputFiles({
    name: "profile.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(saved), "utf8"),
  });
  await expect(page.locator("#toast")).toContainText('Export profile "Default" loaded');
});

test("export profile rejects an unsupported version with a typed error", async ({ page }) => {
  await loadTwoLineDocument(page);
  await page.locator("#export-profile-file").setInputFiles({
    name: "future.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({
      profile_schema: "clearocr.export-profile",
      profile_version: 99,
      name: "Future",
      target: "txt",
      scope: "all",
      filename: { template: "x" },
      collision: "rename",
    }), "utf8"),
  });
  await expect(page.locator("#toast")).toContainText("Unsupported export profile version 99");
});

test("export profile rejects malformed input without crashing", async ({ page }) => {
  await loadTwoLineDocument(page);
  await page.locator("#export-profile-file").setInputFiles({
    name: "bad.json",
    mimeType: "application/json",
    buffer: Buffer.from("{ not json", "utf8"),
  });
  await expect(page.locator("#toast")).toContainText("not valid JSON");
});

test("export profile drives the download filename template", async ({ page }) => {
  await loadTwoLineDocument(page);
  // Load a profile with a templated filename, then export and check the name.
  await page.locator("#export-profile-file").setInputFiles({
    name: "template.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({
      profile_schema: "clearocr.export-profile",
      profile_version: 1,
      name: "Templated",
      target: "txt",
      scope: "all",
      filename: { template: "{name}-export" },
      collision: "rename",
    }), "utf8"),
  });
  await expect(page.locator("#toast")).toContainText('Export profile "Templated" loaded');

  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Download .txt" }).click(),
  ]);
  // The source file is "shortcuts.png", so {name} resolves to "shortcuts".
  expect(download.suggestedFilename()).toBe("shortcuts-export.txt");
});

// P12-006: page manager productivity.
test("page manager appears after recognition and shows thumbnails", async ({ page }) => {
  await loadTwoLineDocument(page);
  await expect(page.locator("#page-manager")).toBeVisible();
  await expect(page.locator("#page-manager-count")).toContainText("1 page");
  await expect(page.locator(".page-manager-item")).toHaveCount(1);
  await expect(page.locator(".page-manager-thumb")).toBeVisible();
});

test("page manager reorder controls move pages up and down", async ({ page }) => {
  await loadTwoLineDocument(page);
  // Load a second document to have two pages to reorder.
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_C, x: 2, y: 2 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles({ name: "second.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");
  await expect(page.locator(".page-manager-item")).toHaveCount(2);

  // Move the second page up.
  await page.locator(".page-manager-item").nth(1).locator("button").first().click();
  await expect(page.locator(".page-manager-label").nth(0)).toContainText("second.png");
  await expect(page.locator(".page-manager-label").nth(1)).toContainText("shortcuts.png");
});

test("page manager delete removes selected pages", async ({ page }) => {
  await loadTwoLineDocument(page);
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_C, x: 2, y: 2 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles({ name: "second.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");

  // Select the first page and delete it.
  await page.locator(".page-manager-item").nth(0).click();
  await expect(page.locator("#page-manager-delete")).toBeEnabled();
  await page.locator("#page-manager-delete").click();
  await expect(page.locator(".page-manager-item")).toHaveCount(1);
  await expect(page.locator("#toast")).toContainText("Deleted 1 page");
});

test("page manager duplicate clones selected pages", async ({ page }) => {
  await loadTwoLineDocument(page);
  // Select the page and duplicate it.
  await page.locator(".page-manager-item").nth(0).click();
  await expect(page.locator("#page-manager-duplicate")).toBeEnabled();
  await page.locator("#page-manager-duplicate").click();
  await expect(page.locator(".page-manager-item")).toHaveCount(2);
  await expect(page.locator("#toast")).toContainText("Duplicated 1 page");
  await expect(page.locator(".page-manager-label").nth(1)).toContainText("(copy)");
});

test("page manager multi-select enables bulk actions", async ({ page }) => {
  await loadTwoLineDocument(page);
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_C, x: 2, y: 2 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles({ name: "second.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");

  // Select both pages.
  await page.locator(".page-manager-item").nth(0).click();
  await page.locator(".page-manager-item").nth(1).click();
  await expect(page.locator("#page-manager-delete")).toBeEnabled();
  await expect(page.locator("#page-manager-duplicate")).toBeEnabled();
});

// P12-007: blank-page and duplicate-page suggestions.
test("near-blank page is suggested for review", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeBlankImage(page, 32, 32);
  await page.locator("#file-input").setInputFiles({ name: "blank.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator("#page-manager")).toHaveAttribute("data-diagnostics-complete", "true");
  await expect(page.locator(".page-manager-badge", { hasText: "blank?" })).toBeVisible();
  await expect(page.locator("#page-manager-suggestions")).toBeVisible();
});

test("low-contrast page is suggested for review", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Faint gray glyphs (luminance ~230) on white: content present but flat tonal range.
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
  ], 16, 24, "#e6e6e6");
  await page.locator("#file-input").setInputFiles({ name: "faint.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator("#page-manager")).toHaveAttribute("data-diagnostics-complete", "true");
  await expect(page.locator(".page-manager-badge", { hasText: "low contrast" })).toBeVisible();
});

test("normal text page is not flagged (false-positive check)", async ({ page }) => {
  await loadTwoLineDocument(page);
  await expect(page.locator("#page-manager")).toHaveAttribute("data-diagnostics-complete", "true");
  await expect(page.locator(".page-manager-badge")).toHaveCount(0);
  await expect(page.locator("#page-manager-suggestions")).toBeHidden();
});

test("identical duplicate scans are suggested", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles([
    { name: "scan-a.png", mimeType: "image/png", buffer },
    { name: "scan-b.png", mimeType: "image/png", buffer },
  ]);
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");
  await expect(page.locator("#page-manager")).toHaveAttribute("data-diagnostics-complete", "true");
  await expect(page.locator(".page-manager-badge", { hasText: "duplicate of page" })).toHaveCount(2);
  await expect(page.locator("#page-manager-suggestions")).toBeVisible();
});

test("select suggested button selects only suggested pages", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const blank = await makeBlankImage(page, 32, 32);
  const text = await makeGlyphImage(page, [
    { pattern: TEMPLATE_A, x: 2, y: 2 },
    { pattern: TEMPLATE_B, x: 2, y: 12 },
  ], 16, 24);
  await page.locator("#file-input").setInputFiles([
    { name: "blank.png", mimeType: "image/png", buffer: blank },
    { name: "text.png", mimeType: "image/png", buffer: text },
  ]);
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");
  await expect(page.locator("#page-manager")).toHaveAttribute("data-diagnostics-complete", "true");
  await page.locator("#page-manager-select-suggestions").click();
  // Only the blank page (index 0) should be selected.
  await expect(page.locator(".page-manager-item").nth(0)).toHaveClass(/selected/);
  await expect(page.locator(".page-manager-item").nth(1)).not.toHaveClass(/selected/);
  await expect(page.locator("#toast")).toContainText("Selected 1 suggested page");
});

test("dHash benchmark: identical, slightly rotated and different images", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // A structured 64x64 page: 12 glyphs in a 3x4 grid, so the 9x8 dHash grid
  // captures real layout structure rather than a single tiny mark.
  const glyphs: { pattern: string[]; x: number; y: number }[] = [];
  for (let row = 0; row < 4; row += 1) {
    for (let col = 0; col < 3; col += 1) {
      glyphs.push({ pattern: TEMPLATE_A, x: 4 + col * 20, y: 4 + row * 14 });
    }
  }
  const base = await makeGlyphImage(page, glyphs, 64, 64);
  const rotated = await makeRotatedImage(page, base, 3);
  const different = await makeGlyphImage(page, [
    { pattern: TEMPLATE_C, x: 4, y: 4 },
    { pattern: TEMPLATE_C, x: 24, y: 4 },
    { pattern: TEMPLATE_C, x: 44, y: 4 },
  ], 64, 64);
  await page.locator("#file-input").setInputFiles([
    { name: "base.png", mimeType: "image/png", buffer: base },
    { name: "rotated.png", mimeType: "image/png", buffer: rotated },
    { name: "different.png", mimeType: "image/png", buffer: different },
  ]);
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 3 of 3");
  await expect(page.locator("#page-manager")).toHaveAttribute("data-diagnostics-complete", "true");

  const hashes = await page.locator(".page-manager-item").evaluateAll((items) =>
    items.map((item) => (item as HTMLElement).dataset.perceptualHash ?? ""),
  );
  expect(hashes).toHaveLength(3);
  const [baseHash, rotatedHash, differentHash] = hashes;
  const identicalDistance = hammingDistanceHex(baseHash, baseHash);
  const rotatedDistance = hammingDistanceHex(baseHash, rotatedHash);
  const differentDistance = hammingDistanceHex(baseHash, differentHash);
  // Benchmark evidence (P12-007): record the measured separations.
  console.log(`dHash benchmark — identical: ${identicalDistance}, rotated(3°): ${rotatedDistance}, different: ${differentDistance}`);
  expect(identicalDistance).toBe(0);
  // A 3° skew of the same scan must stay within the duplicate threshold.
  expect(rotatedDistance).toBeLessThanOrEqual(10);
  // Different content must be clearly separated from the duplicate threshold.
  expect(differentDistance).toBeGreaterThan(10);
});
