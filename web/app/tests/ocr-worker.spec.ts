import { expect, test, type Page } from "@playwright/test";
import { readFile } from "node:fs/promises";

test("runs the experimental shared WASM service and links reviewed text to its source", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = "black";
    ["01110", "10001", "10001", "11111", "10001", "10001", "10001"].forEach((row, y) => {
      [...row].forEach((pixel, x) => { if (pixel === "1") context.fillRect(x + 2, y + 2, 1, 1); });
    });
    return canvas.toDataURL("image/png");
  });
  const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
  const requested: string[] = [];
  page.on("request", (request) => requested.push(request.url()));
  await page.locator("#file-input").setInputFiles({ name: "blank.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();

  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator(".source-region")).toHaveCount(1);
  await expect(page.locator(".review-line textarea")).toHaveValue("A");
  await expect(page.locator(".recognition-result > details > summary")).toContainText("classical-template-baseline");
  await page.getByRole("textbox", { name: "Edit line 1" }).fill("R");
  await expect(page.locator(".review-state")).toHaveText("Edited");
  page.once("dialog", async (dialog) => { await dialog.dismiss(); });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Rerun cancelled");
  await expect(page.getByRole("textbox", { name: "Edit line 1" })).toHaveValue("R");
  await page.locator(".review-line details summary").click();
  await expect(page.locator(".review-line details p")).toHaveText("A");
  await page.getByRole("button", { name: "Accept", exact: true }).click();
  await expect(page.locator(".review-state")).toHaveText("Accepted");
  const jsonDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .json" }).click();
  const jsonDownload = await jsonDownloadPromise;
  const jsonPath = await jsonDownload.path();
  if (!jsonPath) throw new Error("JSON download did not create a file.");
  const exported = JSON.parse(await readFile(jsonPath, "utf8")) as {
    export_schema: string;
    documents: { reviewed_lines: { raw_text: string; current_text: string; review_state: string }[] }[];
  };
  expect(exported.export_schema).toBe("clearocr.review-export");
  expect(exported.documents[0]?.reviewed_lines[0]).toMatchObject({ raw_text: "A", current_text: "R", review_state: "accepted" });
  expect(requested.every((url) => new URL(url).origin === new URL(page.url()).origin)).toBe(true);
  expect(requested.some((url) => new URL(url).pathname.endsWith(".wasm"))).toBe(true);
});

test("exports reviewed text as Markdown with a per-file heading and no page heading for single pages", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = "black";
    ["01110", "10001", "10001", "11111", "10001", "10001", "10001"].forEach((row, y) => {
      [...row].forEach((pixel, x) => { if (pixel === "1") context.fillRect(x + 2, y + 2, 1, 1); });
    });
    return canvas.toDataURL("image/png");
  });
  const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
  await page.locator("#file-input").setInputFiles({ name: "note.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  const mdDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .md" }).click();
  const mdDownload = await mdDownloadPromise;
  expect(mdDownload.suggestedFilename()).toBe("clearocr-results.md");
  const mdPath = await mdDownload.path();
  if (!mdPath) throw new Error("Markdown download did not create a file.");
  const markdown = await readFile(mdPath, "utf8");
  expect(markdown).toContain("# note.png");
  expect(markdown).toMatch(/\n\nA/);
  expect(markdown).not.toContain("## Page");
});

test("reports a worker recognition failure without blocking the workspace", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // A PNG with a valid signature and IHDR dimensions (passes queue sniffing) but a
  // corrupt payload: the WASM decoder rejects it and the worker posts an error
  // response instead of crashing the run.
  const header = Buffer.from("89504e470d0a1a0a0000000d494844520000001000000010080200000090916836", "hex");
  const corrupt = Buffer.concat([header, Buffer.from("not-a-real-idat-chunk")]);
  await page.locator("#file-input").setInputFiles({ name: "corrupt.png", mimeType: "image/png", buffer: corrupt });
  await page.getByRole("button", { name: /Run OCR/ }).click();

  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1", { timeout: 15000 });
  await expect(page.locator(".recognition-error")).toContainText("corrupt.png");
  // The workspace recovers: the run button is usable again and no cancel state sticks.
  await expect(page.getByRole("button", { name: /Run OCR/ })).toBeEnabled();
  await expect(page.locator("#cancel-recognition-button")).toBeHidden();
});

test("bounds object-URL and worker growth across repeated OCR runs", async ({ page }) => {
  // Count URL.createObjectURL/revokeObjectURL calls to prove each run releases the
  // previous run's result URLs instead of leaking them.
  await page.addInitScript(() => {
    const target = window as unknown as { __urlStats?: { created: number; revoked: number } };
    target.__urlStats = { created: 0, revoked: 0 };
    const create = URL.createObjectURL.bind(URL);
    const revoke = URL.revokeObjectURL.bind(URL);
    URL.createObjectURL = (object: Blob | MediaSource): string => { target.__urlStats!.created += 1; return create(object); };
    URL.revokeObjectURL = (url: string): void => { target.__urlStats!.revoked += 1; revoke(url); };
  });
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = "black";
    ["01110", "10001", "10001", "11111", "10001", "10001", "10001"].forEach((row, y) => {
      [...row].forEach((pixel, x) => { if (pixel === "1") context.fillRect(x + 2, y + 2, 1, 1); });
    });
    return canvas.toDataURL("image/png");
  });
  const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
  await page.locator("#file-input").setInputFiles({ name: "leak.png", mimeType: "image/png", buffer });

  // Three sequential runs. Each run replaces the previous results, so the live
  // object-URL count stays bounded: one queue thumbnail plus the current result
  // image. A leak would grow the live count by one per run instead of holding it.
  let baselineLive: number | undefined;
  for (let run = 1; run <= 3; run += 1) {
    await page.getByRole("button", { name: /Run OCR/ }).click();
    await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1", { timeout: 15000 });
    const stats = await page.evaluate(() => {
      const target = window as unknown as { __urlStats?: { created: number; revoked: number } };
      return target.__urlStats ?? { created: 0, revoked: 0 };
    });
    const live = stats.created - stats.revoked;
    if (baselineLive === undefined) baselineLive = live;
    expect(live).toBe(baselineLive);
  }
  // Only the current result remains in the DOM; earlier runs were replaced.
  await expect(page.locator(".recognition-result")).toHaveCount(1);
});

test("cancels a queued worker job and leaves the workspace usable", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png");
  });
  const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
  await page.locator("#file-input").setInputFiles({ name: "cancel.png", mimeType: "image/png", buffer });
  await page.evaluate(() => {
    document.querySelector<HTMLButtonElement>("#recognize-button")?.click();
    document.querySelector<HTMLButtonElement>("#cancel-recognition-button")?.click();
  });

  await expect(page.locator("#recognition-status")).toContainText("Recognition cancelled");
  await expect(page.getByRole("button", { name: /Run OCR/ })).toBeEnabled();
  await expect(page.locator("#cancel-recognition-button")).toBeHidden();
});

// Draws two 5x7 glyphs ("A" and "B") on distinct vertical rows so the classical
// recognizer groups them into two text lines (rows with no vertical overlap never
// merge). Glyphs are spaced apart horizontally so 8-connectivity never merges them
// into one component.
async function drawTwoLineImage(page: Page): Promise<Buffer> {
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 24;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = "black";
    const a = ["01110", "10001", "10001", "11111", "10001", "10001", "10001"];
    const b = ["11110", "10001", "10001", "11110", "10001", "10001", "11110"];
    a.forEach((row, y) => [...row].forEach((pixel, x) => { if (pixel === "1") context.fillRect(x + 2, y + 2, 1, 1); }));
    b.forEach((row, y) => [...row].forEach((pixel, x) => { if (pixel === "1") context.fillRect(x + 2, y + 12, 1, 1); }));
    return canvas.toDataURL("image/png");
  });
  return Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
}

test("splits a review line at the caret and keeps the source overlay in sync", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await drawTwoLineImage(page);
  await page.locator("#file-input").setInputFiles({ name: "split.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  // Two glyphs on distinct rows group into two lines "A" and "B".
  await expect(page.locator(".review-line")).toHaveCount(2);
  await expect(page.locator(".source-region")).toHaveCount(2);

  // Edit line 1 to two characters, place the caret between them, and split.
  const firstLine = page.locator(".review-line").first();
  const editor = firstLine.getByRole("textbox");
  await editor.fill("AB");
  await editor.click();
  await page.evaluate(() => {
    const textarea = document.querySelector<HTMLTextAreaElement>(".review-line textarea");
    if (!textarea) throw new Error("Editor unavailable");
    textarea.setSelectionRange(1, 1);
  });
  await firstLine.getByRole("button", { name: "Split", exact: true }).click();

  await expect(page.locator(".review-line")).toHaveCount(3);
  await expect(page.locator(".source-region")).toHaveCount(3);
  await expect(page.getByRole("textbox", { name: "Edit line 1" })).toHaveValue("A");
  await expect(page.getByRole("textbox", { name: "Edit line 2" })).toHaveValue("B");
  await expect(page.getByRole("textbox", { name: "Edit line 3" })).toHaveValue("B");
});

test("merges, deletes and reorders review lines with pointer and keyboard parity", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await drawTwoLineImage(page);
  await page.locator("#file-input").setInputFiles({ name: "ops.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator(".review-line")).toHaveCount(2);

  // Merge down: the two lines become one joined line.
  await page.locator(".review-line").first().getByRole("button", { name: "Merge down" }).click();
  await expect(page.locator(".review-line")).toHaveCount(1);
  await expect(page.getByRole("textbox", { name: "Edit line 1" })).toHaveValue("A B");

  // Split the merged line back into two, then reorder with the move buttons.
  const mergedLine = page.locator(".review-line").first();
  const editor = mergedLine.getByRole("textbox");
  await editor.click();
  await page.evaluate(() => {
    const textarea = document.querySelector<HTMLTextAreaElement>(".review-line textarea");
    if (!textarea) throw new Error("Editor unavailable");
    textarea.setSelectionRange(1, 1);
  });
  await mergedLine.getByRole("button", { name: "Split", exact: true }).click();
  await expect(page.locator(".review-line")).toHaveCount(2);
  // Splitting "A B" at the caret after "A" yields "A" and " B" (the space stays
  // with the right half).
  await expect(page.getByRole("textbox", { name: "Edit line 1" })).toHaveValue("A");
  await expect(page.getByRole("textbox", { name: "Edit line 2" })).toHaveValue(" B");
  await page.locator(".review-line").nth(1).getByRole("button", { name: "Move up" }).click();
  await expect(page.getByRole("textbox", { name: "Edit line 1" })).toHaveValue(" B");
  await expect(page.getByRole("textbox", { name: "Edit line 2" })).toHaveValue("A");

  // Delete the first line; the remaining line is renumbered.
  await page.locator(".review-line").first().getByRole("button", { name: "Delete" }).click();
  await expect(page.locator(".review-line")).toHaveCount(1);
  await expect(page.getByRole("textbox", { name: "Edit line 1" })).toHaveValue("A");

  // Keyboard parity: activating a source region with Enter selects the matching row.
  await page.locator(".source-region").first().focus();
  await page.keyboard.press("Enter");
  await expect(page.locator(".review-line.active")).toHaveCount(1);
});

test("exports only the selected lines when the export scope is the selection", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await drawTwoLineImage(page);
  await page.locator("#file-input").setInputFiles({ name: "scope.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator(".review-line")).toHaveCount(2);

  // Select only line 1; the scope option count tracks the selection live.
  await page.locator(".review-line").first().getByRole("checkbox").check();
  await expect(page.locator("#export-scope option", { hasText: "Selected lines (1)" })).toHaveCount(1);

  await page.locator("#export-scope").selectOption("selected");
  const txtDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .txt" }).click();
  const txtDownload = await txtDownloadPromise;
  const txtPath = await txtDownload.path();
  if (!txtPath) throw new Error("TXT download did not create a file.");
  const text = await readFile(txtPath, "utf8");
  expect(text).toContain("A");
  expect(text).not.toContain("B");

  // With nothing selected, the selection scope refuses to export and explains why.
  await page.locator(".review-line").first().getByRole("checkbox").uncheck();
  await expect(page.locator("#export-scope option", { hasText: "Selected lines (0)" })).toHaveCount(1);
  const strayDownload = page.waitForEvent("download", { timeout: 1500 }).catch(() => null);
  await page.getByRole("button", { name: "Download .txt" }).click();
  expect(await strayDownload).toBeNull();
  await expect(page.locator("#toast")).toContainText("Select at least one line");
});

test("exports a single page scope for one document only", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await drawTwoLineImage(page);
  await page.locator("#file-input").setInputFiles([
    { name: "first.png", mimeType: "image/png", buffer },
    { name: "second.png", mimeType: "image/png", buffer },
  ]);
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");

  await expect(page.locator("#export-scope option", { hasText: "first.png · Page 1" })).toHaveCount(1);
  await expect(page.locator("#export-scope option", { hasText: "second.png · Page 1" })).toHaveCount(1);

  await page.locator("#export-scope").selectOption({ label: "first.png · Page 1" });
  const txtDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .txt" }).click();
  const txtDownload = await txtDownloadPromise;
  const txtPath = await txtDownload.path();
  if (!txtPath) throw new Error("TXT download did not create a file.");
  const text = await readFile(txtPath, "utf8");
  expect(text).toContain("first.png");
  expect(text).not.toContain("second.png");
});

test("round-trips Unicode edited text through TXT and JSON exports", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = "black";
    ["01110", "10001", "10001", "11111", "10001", "10001", "10001"].forEach((row, y) => {
      [...row].forEach((pixel, x) => { if (pixel === "1") context.fillRect(x + 2, y + 2, 1, 1); });
    });
    return canvas.toDataURL("image/png");
  });
  const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
  await page.locator("#file-input").setInputFiles({ name: "unicode.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  const unicode = "Héllo Wörld — 日本語 ✓";
  await page.getByRole("textbox", { name: "Edit line 1" }).fill(unicode);

  const txtDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .txt" }).click();
  const txtDownload = await txtDownloadPromise;
  const txtPath = await txtDownload.path();
  if (!txtPath) throw new Error("TXT download did not create a file.");
  expect(await readFile(txtPath, "utf8")).toContain(unicode);

  const jsonDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .json" }).click();
  const jsonDownload = await jsonDownloadPromise;
  const jsonPath = await jsonDownload.path();
  if (!jsonPath) throw new Error("JSON download did not create a file.");
  const exported = JSON.parse(await readFile(jsonPath, "utf8")) as {
    documents: { reviewed_lines: { current_text: string }[] }[];
  };
  expect(exported.documents[0]?.reviewed_lines[0]?.current_text).toBe(unicode);
});

test("exports long edited text in review order without truncation", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const buffer = await drawTwoLineImage(page);
  await page.locator("#file-input").setInputFiles({ name: "order.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");

  const long = "x".repeat(500);
  await page.getByRole("textbox", { name: "Edit line 1" }).fill(long);
  const txtDownloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .txt" }).click();
  const txtDownload = await txtDownloadPromise;
  const txtPath = await txtDownload.path();
  if (!txtPath) throw new Error("TXT download did not create a file.");
  const text = await readFile(txtPath, "utf8");
  expect(text).toContain(long);
  // Review order is preserved: the edited first line precedes the second line.
  expect(text.indexOf(long)).toBeLessThan(text.indexOf("B"));
});
