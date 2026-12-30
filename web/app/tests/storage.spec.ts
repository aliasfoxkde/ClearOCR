import { expect, test } from "@playwright/test";

const DB_NAME = "clearocr-local-library";
const STORE_NAME = "documents";
const DB_VERSION = 2;

async function countDocuments(page: import("@playwright/test").Page): Promise<number> {
  return page.evaluate(
    async ([dbName, storeName, dbVersion]) => {
      const request = indexedDB.open(dbName, dbVersion);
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
    [DB_NAME, STORE_NAME, DB_VERSION] as const,
  );
}

async function revisionCount(page: import("@playwright/test").Page, title: string): Promise<number> {
  return page.evaluate(
    async ([dbName, storeName, docTitle, dbVersion]) => {
      const request = indexedDB.open(dbName, dbVersion);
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
    [DB_NAME, STORE_NAME, title, DB_VERSION] as const,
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

async function seedHistoryDocument(page: import("@playwright/test").Page): Promise<void> {
  await page.goto("/ClearOCR/app/");
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("button", { name: "Enable local library" }).click();
  await page.getByRole("button", { name: "New document" }).click();
  await page.getByRole("textbox", { name: "Document title" }).fill("Quarterly report");
  await page.locator("#document-category").selectOption("Report");
  await page.getByLabel("Markdown text").fill("# Quarterly report\n\nRevenue grew 12 percent in Q3.\n\nExpenses stayed flat.");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveText("Saved locally");
  await page.getByLabel("Markdown text").fill("# Quarterly report\n\nRevenue grew 15 percent in Q3.\n\nExpenses stayed flat.");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveText("Saved locally");
}

test("searches history and locates matching lines", async ({ page }) => {
  await seedHistoryDocument(page);
  await page.getByRole("button", { name: "History" }).first().click();
  await expect(page.locator("#history-toolbar")).toBeVisible();
  await page.getByLabel("Search history").fill("revenue");
  await expect(page.locator("#history-results")).toBeVisible();
  const rows = page.locator("#history-results .history-row");
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toContainText("Quarterly report");
  await expect(rows.first().locator(".history-locators")).toContainText("Line 3");
  await expect(rows.first().locator(".history-locators")).toContainText("Revenue grew");
});

test("history search filters by category and tag", async ({ page }) => {
  await seedHistoryDocument(page);
  await page.getByRole("button", { name: "History" }).first().click();
  await page.getByLabel("Filter by category").selectOption("Report");
  await expect(page.locator("#history-results .history-row")).toHaveCount(2);
  await page.getByLabel("Filter by category").selectOption("Invoice");
  await expect(page.locator("#history-results")).toContainText("No saved versions match");
  await page.getByRole("button", { name: "Clear filters" }).click();
  await expect(page.locator("#history-results")).toBeHidden();
  await expect(page.locator("#history-list .history-row")).toHaveCount(2);
});

test("exports history search results as versioned JSON", async ({ page }) => {
  await seedHistoryDocument(page);
  await page.getByRole("button", { name: "History" }).first().click();
  await page.getByLabel("Search history").fill("revenue");
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export results" }).click();
  const file = await download;
  expect(file.suggestedFilename()).toBe("clearocr-history-search.json");
  const stream = await file.createReadStream();
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(chunk as Buffer);
  const payload = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  expect(payload.schemaVersion).toBe(1);
  expect(payload.query).toBe("revenue");
  expect(payload.resultCount).toBe(2);
  expect(payload.results[0].locators[0].line).toBeGreaterThan(0);
});

test("deletes a single revision without touching the document", async ({ page }) => {
  await seedHistoryDocument(page);
  expect(await revisionCount(page, "Quarterly report")).toBe(1);
  await page.getByRole("button", { name: "History" }).first().click();
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByRole("button", { name: "Delete version" }).first().click();
  await expect(page.locator("#history-list .history-row")).toHaveCount(1);
  expect(await revisionCount(page, "Quarterly report")).toBe(0);
  expect(await countDocuments(page)).toBe(1);
});

test("migrates a version-1 database to version 2 without data loss", async ({ page }) => {
  // Seed a document through the app (which creates the database at version 2),
  // then simulate a pre-P12-009 install: close the app's connection, delete
  // the database, and recreate it at version 1 with the same records. The
  // app must then upgrade the version-1 database to version 2 and keep the
  // data intact.
  await seedHistoryDocument(page);
  const seeded = await page.evaluate(async ([dbName, storeName]) => {
    const request = indexedDB.open(dbName, 2);
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const tx = db.transaction(storeName, "readonly");
    const all = tx.objectStore(storeName).getAll();
    const docs = await new Promise<Array<{ title: string; revisions: unknown[] }>>((resolve, reject) => {
      all.onsuccess = () => resolve(all.result);
      all.onerror = () => reject(all.error);
    });
    db.close();
    return docs;
  }, [DB_NAME, STORE_NAME] as const);
  expect(seeded).toHaveLength(1);
  expect(seeded[0].title).toBe("Quarterly report");
  expect(seeded[0].revisions).toHaveLength(1);

  // Recreate the database at version 1 with the same records, as a
  // pre-P12-009 build would have left it.
  await page.evaluate(async ([dbName, storeName, docs]) => {
    await new Promise<void>((resolve, reject) => {
      const request = indexedDB.deleteDatabase(dbName);
      request.onsuccess = () => resolve();
      request.onerror = () => reject(request.error);
      request.onblocked = () => reject(new Error("blocked"));
    });
    const request = indexedDB.open(dbName, 1);
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      request.onupgradeneeded = () => {
        request.result.createObjectStore(storeName, { keyPath: "id" });
      };
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const tx = db.transaction(storeName, "readwrite");
    for (const doc of docs) tx.objectStore(storeName).put(doc as Record<string, unknown>);
    await new Promise<void>((resolve, reject) => {
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
    db.close();
  }, [DB_NAME, STORE_NAME, seeded] as const);

  // The app must now upgrade the version-1 database to version 2.
  await page.reload();
  await page.getByRole("button", { name: "History" }).first().click();
  await expect(page.locator("#history-list .history-row")).toHaveCount(2);
  const afterVersion = await page.evaluate(async ([dbName]) => {
    const request = indexedDB.open(dbName, 2);
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const version = db.version;
    db.close();
    return version;
  }, [DB_NAME] as const);
  expect(afterVersion).toBe(2);
});

test("shows a friendly message when the storage quota is exceeded", async ({ page }) => {
  await seedHistoryDocument(page);
  // Simulate exhausted browser storage: the next write request fails with a
  // QuotaExceededError, which aborts the save transaction.
  await page.evaluate(() => {
    const original = IDBObjectStore.prototype.put;
    IDBObjectStore.prototype.put = function patched(value: unknown, key?: IDBValidKey) {
      const transaction = this.transaction;
      const error = new DOMException("quota exceeded", "QuotaExceededError");
      const request = original.call(this, value as never, key) as IDBRequest;
      queueMicrotask(() => {
        try {
          Object.defineProperty(transaction, "error", { value: error, configurable: true });
          transaction.abort();
        } catch {
          // The transaction may have already completed.
        }
      });
      return request;
    };
  });
  await page.getByRole("button", { name: "Studio" }).first().click();
  await page.getByRole("textbox", { name: "Document title" }).fill("Quarterly report");
  await page.getByLabel("Markdown text").fill("# Quarterly report\n\nUpdated after quota test.");
  await page.getByRole("button", { name: "Save document" }).click();
  await expect(page.locator("#editor-save-state")).toHaveClass(/error/);
  await expect(page.locator("#editor-save-state")).toContainText("storage is full");
});