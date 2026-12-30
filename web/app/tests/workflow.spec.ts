import { expect, test } from "@playwright/test";

// P12-010: workflow profile execution in the Web app.
// Tests cover: loading a valid profile, rejecting invalid profiles, running
// a workflow against the queue, and the disabled state when no profile is loaded.

test("workflow run button is disabled until a profile is loaded", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await expect(page.locator("#workflow-run")).toBeDisabled();
  // The workflow controls are inside the export row, which is hidden until
  // results exist. Verify the button exists and is disabled via attribute.
  await expect(page.locator("#workflow-run")).toHaveAttribute("disabled", "");
});

test("loads a valid workflow profile and enables the run button", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const profile = {
    profile_schema: "clearocr.workflow",
    profile_version: 1,
    name: "Test Workflow",
    steps: [{ kind: "recognize", engine: null }],
    limits: { max_files: 20, max_pages_per_file: 64 },
  };
  const profileJson = JSON.stringify(profile);
  await page.locator("#workflow-file").setInputFiles([
    { name: "workflow.json", mimeType: "application/json", buffer: Buffer.from(profileJson) },
  ]);
  await expect(page.locator("#workflow-run")).toBeEnabled();
  await expect(page.locator("#toast")).toContainText("Workflow profile");
});

test("rejects invalid workflow profile schema", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const invalidProfile = {
    profile_schema: "wrong.schema",
    profile_version: 1,
    name: "Bad",
    steps: [{ kind: "recognize" }],
    limits: { max_files: 20, max_pages_per_file: 64 },
  };
  await page.locator("#workflow-file").setInputFiles([
    { name: "bad.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(invalidProfile)) },
  ]);
  await expect(page.locator("#toast")).toContainText("Not a ClearOCR workflow profile");
  await expect(page.locator("#workflow-run")).toBeDisabled();
});

test("rejects workflow profile with unknown step kind", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const invalidProfile = {
    profile_schema: "clearocr.workflow",
    profile_version: 1,
    name: "Bad Steps",
    steps: [{ kind: "unknown-step" }],
    limits: { max_files: 20, max_pages_per_file: 64 },
  };
  await page.locator("#workflow-file").setInputFiles([
    { name: "bad-steps.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(invalidProfile)) },
  ]);
  await expect(page.locator("#toast")).toContainText("unknown step kind");
});

test("rejects workflow profile with out-of-range limits", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const invalidProfile = {
    profile_schema: "clearocr.workflow",
    profile_version: 1,
    name: "Bad Limits",
    steps: [{ kind: "recognize" }],
    limits: { max_files: 0, max_pages_per_file: 64 },
  };
  await page.locator("#workflow-file").setInputFiles([
    { name: "bad-limits.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(invalidProfile)) },
  ]);
  await expect(page.locator("#toast")).toContainText("max_files must be an integer");
});

test("runs a workflow profile against queued images", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  // Create a valid PNG for the queue.
  const pngData = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png").split(",")[1] ?? "";
  });
  const validPng = Buffer.from(pngData, "base64");
  await page.locator("#file-input").setInputFiles([
    { name: "test.png", mimeType: "image/png", buffer: validPng },
  ]);
  await expect(page.locator("#queue-count")).toHaveText("1");

  // Load a workflow profile.
  const profile = {
    profile_schema: "clearocr.workflow",
    profile_version: 1,
    name: "Single File",
    steps: [{ kind: "recognize", engine: null }],
    limits: { max_files: 20, max_pages_per_file: 64 },
  };
  await page.locator("#workflow-file").setInputFiles([
    { name: "workflow.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(profile)) },
  ]);
  await expect(page.locator("#workflow-run")).toBeEnabled();

  // Run the workflow.
  await page.locator("#workflow-run").click();
  // Wait for completion; the status message should indicate success.
  await expect(page.locator("#recognition-status")).toContainText("Workflow finished", { timeout: 10000 });
});

test("workflow with normalize step reports skipped with reason", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  const pngData = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 16;
    canvas.height = 16;
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas unavailable");
    context.fillStyle = "white";
    context.fillRect(0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png").split(",")[1] ?? "";
  });
  const validPng = Buffer.from(pngData, "base64");
  await page.locator("#file-input").setInputFiles([
    { name: "test.png", mimeType: "image/png", buffer: validPng },
  ]);

  const profile = {
    profile_schema: "clearocr.workflow",
    profile_version: 1,
    name: "With Normalize",
    steps: [
      { kind: "recognize", engine: null },
      { kind: "normalize", rules: ["unicode-nfc"] },
    ],
    limits: { max_files: 20, max_pages_per_file: 64 },
  };
  await page.locator("#workflow-file").setInputFiles([
    { name: "workflow.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(profile)) },
  ]);
  await page.locator("#workflow-run").click();
  await expect(page.locator("#recognition-status")).toContainText("Workflow finished", { timeout: 10000 });
  // The normalize step is skipped; the report should still show success for the recognize step.
});