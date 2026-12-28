import { expect, test } from "@playwright/test";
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
  await page.locator(".preparation-controls > summary").click();
  await page.locator("#prep-brightness").evaluate((input: HTMLInputElement) => {
    input.value = "12";
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await page.locator("#prep-contrast").evaluate((input: HTMLInputElement) => {
    input.value = "-8";
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await page.locator("#prep-threshold-enabled").check();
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
    documents: {
      ocr_document: { provenance: { transforms: string[] } };
      reviewed_lines: { raw_text: string; current_text: string; review_state: string }[];
    }[];
  };
  expect(exported.export_schema).toBe("clearocr.review-export");
  expect(exported.documents[0]?.reviewed_lines[0]).toMatchObject({ raw_text: "A", current_text: "R", review_state: "accepted" });
  expect(exported.documents[0]?.ocr_document.provenance.transforms).toEqual(["grayscale", "brightness:12", "contrast:-8", "threshold:128"]);
  expect(requested.every((url) => new URL(url).origin === new URL(page.url()).origin)).toBe(true);
  expect(requested.some((url) => new URL(url).pathname.endsWith(".wasm"))).toBe(true);
});

test("rotates a working raster while mapping OCR geometry to the original source", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 20;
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
  await page.locator(".preparation-controls > summary").click();
  await page.locator("#prep-rotation").selectOption("90");
  await page.locator("#file-input").setInputFiles({ name: "rotated-source.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  await expect(page.locator(".source-image-frame svg")).toHaveAttribute("viewBox", "0 0 20 16");
  await expect(page.locator(".source-image-frame svg g")).toHaveAttribute("transform", "matrix(0 -1 1 0 0 16)");

  const downloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download .json" }).click();
  const download = await downloadPromise;
  const jsonPath = await download.path();
  if (!jsonPath) throw new Error("JSON download did not create a file.");
  const exported = JSON.parse(await readFile(jsonPath, "utf8")) as {
    documents: { ocr_document: { pages: { width: number; height: number; source: unknown }[]; provenance: { transforms: string[] } } }[];
  };
  expect(exported.documents[0]?.ocr_document.pages[0]).toMatchObject({
    width: 16,
    height: 20,
    source: { kind: "raster", source_width: 20, source_height: 16, raster_to_source: { xx: 0, xy: 1, yx: -1, yy: 0, x0: 0, y0: 16 } },
  });
  expect(exported.documents[0]?.ocr_document.provenance.transforms).toEqual(["rotate_clockwise:90"]);
});

test("keeps source-region selection linked to the correct review row across pages", async ({ page }) => {
  const documentResult = {
    schema_version: 2,
    document_id: "two-page-document",
    pages: ["first", "second"].map((text, index) => ({
      id: `page-${index + 1}`,
      index,
      width: 16,
      height: 16,
      source: { kind: "raster", source_width: 16, source_height: 16, raster_to_source: { xx: 1, xy: 0, yx: 0, yy: 1, x0: 0, y0: 0 } },
      lines: [{
        id: `line-${index + 1}`,
        order: 0,
        text,
        bounds: { x: 2, y: 2, width: 8, height: 8 },
        glyphs: [],
      }],
      diagnostics: null,
      routing: null,
    })),
    provenance: { engine: { id: "fixture-engine", version: "test" }, schema_version: 2, transforms: [] },
    warnings: [],
  };
  await page.route("**/ocr-worker-*.js", (route) => route.fulfill({
    status: 200,
    contentType: "text/javascript",
    body: `self.onmessage = ({ data }) => self.postMessage({ id: data.id, document: ${JSON.stringify(documentResult)} });`,
  }));
  await page.goto("/ClearOCR/app/");
  const dataUrl = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    return canvas.toDataURL("image/png");
  });
  const buffer = Buffer.from(dataUrl.split(",")[1] ?? "", "base64");
  await page.locator("#file-input").setInputFiles({ name: "two-page.png", mimeType: "image/png", buffer });
  await page.getByRole("button", { name: /Run OCR/ }).click();
  await expect(page.locator("#recognition-status")).toContainText("Finished 1 of 1");
  const regions = page.locator(".source-region");
  await expect(regions).toHaveCount(2);
  await regions.nth(1).focus();
  await regions.nth(1).press("Enter");
  await expect(page.locator(".review-line").nth(1)).toHaveClass(/active/);
  await expect(page.locator(".review-line").nth(0)).not.toHaveClass(/active/);
  await expect(page.locator(".review-line").nth(1).locator("textarea")).toBeFocused();
});

test("restarts a crashed OCR worker and continues with later files", async ({ page }) => {
  let workerLoads = 0;
  await page.route("**/ocr-worker-*.js", async (route) => {
    workerLoads += 1;
    if (workerLoads === 1) {
      await route.fulfill({ status: 200, contentType: "text/javascript", body: "export {" });
    } else {
      await route.continue();
    }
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
  await page.locator("#file-input").setInputFiles([
    { name: "worker-crash.png", mimeType: "image/png", buffer },
    { name: "worker-recovered.png", mimeType: "image/png", buffer },
  ]);
  await page.getByRole("button", { name: /Run OCR/ }).click();

  await expect(page.locator("#recognition-status")).toContainText("Finished 2 of 2");
  await expect(page.locator(".recognition-error")).toContainText("worker-crash.png");
  await expect(page.locator(".recognition-result h3")).toHaveText("worker-recovered.png");
  expect(workerLoads).toBe(2);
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
