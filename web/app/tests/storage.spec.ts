import { expect, test } from "@playwright/test";

const DB_NAME = "clearocr-local-library";
const STORE_NAME = "documents";

async function countDocuments(page: import("@playwright/test").Page): Promise<number> {
  return page.evaluate(
    async ([dbName, storeName]) => {
      const request = indexedDB.open(dbName, 1);
      return new Promise<number>((resolve, reject) => {
        request.onsuccess = () => {
          const db = request.result;
          if (!db.objectStoreNames.contains(storeName)) {
            db.close();
            resolve(0);
            return;
          }
          const tx = db.transaction(storeName, "readonly");
          const getAll = tx.objectStore(storeName).getAll();
          getAll.onsuccess = () => {
            db.close();
            resolve(getAll.result.length);
          };
          getAll.onerror = () => {
            db.close();
            reject(getAll.error);
          };
        };
        request.onerror = () => reject(request.error);
      });
    },
    [DB_NAME, STORE_NAME] as const,
  );
}

async function revisionCount(page: import("@playwright/test").Page, title: string): Promise<number> {
  return page.evaluate(
    async ([dbName, storeName, docTitle]) => {
      const request = indexedDB.open(dbName, 1);
      return new Promise<number>((resolve, reject) => {
        request.onsuccess = () => {
          const db = request.result;
          const tx = db.transaction(storeName, "readonly");
          const getAll = tx.objectStore(storeName).getAll();
          getAll.onsuccess = () => {
            db.close();
            const doc = getAll.result.find((d: { title: string }) => d.title === docTitle);
            resolve(doc ? (doc.revisions?.length ?? 0) : -1);
          };
          getAll.onerror = () => {
            db.close();
            reject(getAll.error);
          };
        };
        request.onerror = () => reject(request.error);
      });
    },
    [DB_NAME, STORE_NAME, title] as const,
  );
}

test("does not create the local database before opt-in consent", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await expect(page.locator("#library-consent")).toBeVisible();
  const dbNames = await page.evaluate(async () => {
    const dbs = await indexedDB.databases();
    return dbs.map((db) => db.name);
  });
  expect(dbNames).not.toContain(DB_NAME);
});

test("cascade-deletes a document together with its revision history", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.getByRole("button", { name: "New document" }).click();
  await page.getByRole("textbox", { name: "Document title" }).fill("Cascade test");
  await page.getByLabel("Markdown text").fill("# Version 1");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.getByRole("button", { name: /Cascade test/ })).toBeVisible();
  await page.getByLabel("Markdown text").fill("# Version 2");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveText("Saved locally");
  expect(await revisionCount(page, "Cascade test")).toBe(1);

  page.once("dialog", (dialog) => dialog.accept());
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(page.locator("#editor-empty")).toBeVisible();
  expect(await countDocuments(page)).toBe(0);
});

test("caps revision history at the configured limit", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.getByRole("button", { name: "New document" }).click();
  await page.getByRole("textbox", { name: "Document title" }).fill("Revision cap test");
  const editor = page.getByLabel("Markdown text");
  await editor.fill("# Version 0");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveText("Saved locally");
  for (let i = 1; i <= 21; i++) {
    await editor.fill(`# Version ${i}`);
    await page.getByRole("button", { name: "Save document" }).click();
    await expect(page.locator("#editor-save-state")).toHaveText("Saved locally");
  }
  expect(await revisionCount(page, "Revision cap test")).toBe(20);
});

test("rejects Markdown above the 1 MB local document limit", async ({ page }) => {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.getByRole("button", { name: "New document" }).click();
  await page.getByRole("textbox", { name: "Document title" }).fill("Size limit test");
  await page.evaluate(() => {
    const editor = document.getElementById("markdown-editor") as HTMLTextAreaElement;
    // 600k three-byte characters = 1.8 MB UTF-8, under the 1,000,000-character DOM cap.
    editor.value = "é".repeat(600_000);
    editor.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveClass(/error/);
  await expect(page.locator("#editor-save-state")).toContainText("1 MB");
});

test("does not log document content to the console", async ({ page }) => {
  const consoleMessages: string[] = [];
  page.on("console", (msg) => consoleMessages.push(msg.text()));
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.getByRole("button", { name: "New document" }).click();
  const secret = "SECRET-DOC-CONTENT-42";
  await page.getByRole("textbox", { name: "Document title" }).fill(secret);
  await page.getByLabel("Markdown text").fill(`# ${secret}\n\n${secret}`);
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveText("Saved locally");
  const leaked = consoleMessages.filter((m) => m.includes(secret));
  expect(leaked).toHaveLength(0);
});