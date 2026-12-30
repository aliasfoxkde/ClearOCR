export const DOCUMENTS_DATABASE = "clearocr-local-library";
export const DOCUMENTS_OBJECT_STORE = "documents";
/**
 * IndexedDB schema version. Bump only with a matching migration in
 * `open()` and a migration test. Version 2 added the revision-delete and
 * quota-handling contract (P12-009); stored records are unchanged, so the
 * upgrade is data-preserving.
 */
export const DOCUMENTS_DATABASE_VERSION = 2;

/** Thrown when the browser storage quota is exhausted; callers show a friendly message. */
export class LibraryQuotaError extends Error {
  constructor(message = "Local storage is full. Delete saved documents or older versions to free space.") {
    super(message);
    this.name = "LibraryQuotaError";
  }
}

function isQuotaError(error: unknown): boolean {
  return error instanceof DOMException
    && (error.name === "QuotaExceededError" || error.name === "TimeoutError" || error.code === 22 || error.code === 1014);
}
export const MAX_MARKDOWN_BYTES = 1_000_000;
const MAX_REVISIONS = 20;
export const MAX_DOCUMENT_TAGS = 12;
export const MAX_TAG_LENGTH = 32;

export const DOCUMENT_CATEGORIES = [
  "Uncategorized",
  "Invoice",
  "Receipt",
  "Contract",
  "Form",
  "Letter",
  "Report",
  "Notes",
] as const;

export type DocumentCategory = (typeof DOCUMENT_CATEGORIES)[number];
export type CategoryOrigin = "filename" | "manual";

export interface DocumentRevision {
  id: string;
  savedAt: string;
  title: string;
  category: DocumentCategory;
  tags: string[];
  markdown: string;
}

export interface LocalDocument {
  id: string;
  title: string;
  sourceFilename: string | null;
  category: DocumentCategory;
  categoryOrigin: CategoryOrigin;
  tags: string[];
  createdAt: string;
  updatedAt: string;
  markdown: string;
  revisions: DocumentRevision[];
}

export interface DocumentDraft {
  id?: string;
  title: string;
  sourceFilename: string | null;
  category: DocumentCategory;
  categoryOrigin: CategoryOrigin;
  tags?: string[];
  markdown: string;
}

const OPT_IN_KEY = "clearocr-local-library-enabled";

export function isLibraryEnabled(): boolean {
  try {
    return window.localStorage.getItem(OPT_IN_KEY) === "yes";
  } catch {
    return false;
  }
}

export function setLibraryEnabled(enabled: boolean): void {
  if (enabled) window.localStorage.setItem(OPT_IN_KEY, "yes");
  else window.localStorage.removeItem(OPT_IN_KEY);
}

export function suggestCategory(filename: string): DocumentCategory {
  const name = filename.toLocaleLowerCase().replace(/[._-]+/g, " ");
  const rules: ReadonlyArray<[DocumentCategory, RegExp]> = [
    ["Invoice", /\b(invoice|inv|billing|bill)\b/],
    ["Receipt", /\b(receipt|purchase|transaction|pos)\b/],
    ["Contract", /\b(contract|agreement|nda|lease)\b/],
    ["Form", /\b(form|application|registration|intake)\b/],
    ["Letter", /\b(letter|correspondence|memo)\b/],
    ["Report", /\b(report|summary|analysis|statement)\b/],
    ["Notes", /\b(notes?|meeting|minutes|draft)\b/],
  ];
  return rules.find(([, pattern]) => pattern.test(name))?.[0] ?? "Uncategorized";
}

export function titleFromFilename(filename: string): string {
  const basename = filename.split(/[\\/]/).pop() ?? filename;
  const title = basename.replace(/\.[^.]+$/, "").replace(/[._-]+/g, " ").trim();
  return title || "Untitled document";
}

export function createDocumentId(): string {
  return crypto.randomUUID();
}

export function createRevision(document: LocalDocument): DocumentRevision {
  return {
    id: createDocumentId(),
    savedAt: new Date().toISOString(),
    title: document.title,
    category: document.category,
    tags: [...(document.tags ?? [])],
    markdown: document.markdown,
  };
}

export function normalizeTags(tags: readonly string[]): string[] {
  const normalized: string[] = [];
  const seen = new Set<string>();
  for (const rawTag of tags) {
    const tag = rawTag.trim().replace(/\s+/g, " ");
    const key = tag.toLocaleLowerCase();
    if (!tag || seen.has(key)) continue;
    seen.add(key);
    normalized.push(tag);
  }
  return normalized;
}

export function validateDocumentDraft(draft: DocumentDraft): string | null {
  if (!draft.title.trim()) return "Give this document a title before saving.";
  if (new TextEncoder().encode(draft.markdown).byteLength > MAX_MARKDOWN_BYTES) {
    return "Markdown is larger than the 1 MB local document limit.";
  }
  if (!DOCUMENT_CATEGORIES.includes(draft.category)) return "Choose a supported document category.";
  const tags = draft.tags ?? [];
  if (tags.length > MAX_DOCUMENT_TAGS) return `Keep this document to ${MAX_DOCUMENT_TAGS} tags or fewer.`;
  if (tags.some((tag) => !tag.trim() || tag.trim().length > MAX_TAG_LENGTH)) {
    return `Each tag must contain 1 to ${MAX_TAG_LENGTH} characters.`;
  }
  return null;
}

function requestResult<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error("Local library request failed."));
  });
}

function transactionDone(transaction: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () => reject(transaction.error ?? new Error("Local library transaction was aborted."));
    transaction.onerror = () => reject(transaction.error ?? new Error("Local library transaction failed."));
  });
}

export class LocalDocumentLibrary {
  private database: IDBDatabase | null = null;

  close(): void {
    this.database?.close();
    this.database = null;
  }

  async open(): Promise<void> {
    if (!isLibraryEnabled()) throw new Error("Local document saving is not enabled.");
    if (!("indexedDB" in window)) throw new Error("This browser does not provide local document storage.");
    if (this.database) return;
    const request = indexedDB.open(DOCUMENTS_DATABASE, DOCUMENTS_DATABASE_VERSION);
    request.onupgradeneeded = () => {
      // Migration path: fresh installs (oldVersion 0) and upgrades from
      // version 1 both land here. The documents store shape is unchanged,
      // so existing records survive the upgrade untouched.
      if (!request.result.objectStoreNames.contains(DOCUMENTS_OBJECT_STORE)) {
        request.result.createObjectStore(DOCUMENTS_OBJECT_STORE, { keyPath: "id" });
      }
    };
    this.database = await requestResult(request);
    this.database.onversionchange = () => {
      this.database?.close();
      this.database = null;
    };
  }

  async list(): Promise<LocalDocument[]> {
    await this.open();
    const transaction = this.database!.transaction(DOCUMENTS_OBJECT_STORE, "readonly");
    const documents = await requestResult(transaction.objectStore(DOCUMENTS_OBJECT_STORE).getAll()) as LocalDocument[];
    await transactionDone(transaction);
    return documents.sort((left, right) => right.updatedAt.localeCompare(left.updatedAt));
  }

  async get(id: string): Promise<LocalDocument | undefined> {
    await this.open();
    const transaction = this.database!.transaction(DOCUMENTS_OBJECT_STORE, "readonly");
    const document = await requestResult(transaction.objectStore(DOCUMENTS_OBJECT_STORE).get(id)) as LocalDocument | undefined;
    await transactionDone(transaction);
    return document;
  }

  async save(draft: DocumentDraft): Promise<LocalDocument> {
    await this.open();
    const validation = validateDocumentDraft(draft);
    if (validation) throw new Error(validation);
    const now = new Date().toISOString();
    const current = draft.id ? await this.get(draft.id) : undefined;
    const tags = normalizeTags(draft.tags ?? []);
    const changed = Boolean(current && (current.title !== draft.title.trim() || current.category !== draft.category || JSON.stringify(current.tags ?? []) !== JSON.stringify(tags) || current.markdown !== draft.markdown));
    const revision = current && changed ? createRevision(current) : undefined;
    const document: LocalDocument = {
      id: current?.id ?? draft.id ?? createDocumentId(),
      title: draft.title.trim(),
      sourceFilename: draft.sourceFilename?.trim() || null,
      category: draft.category,
      categoryOrigin: draft.categoryOrigin,
      tags,
      createdAt: current?.createdAt ?? now,
      updatedAt: now,
      markdown: draft.markdown,
      revisions: current && revision ? [...current.revisions, revision].slice(-MAX_REVISIONS) : (current?.revisions ?? []),
    };
    const transaction = this.database!.transaction(DOCUMENTS_OBJECT_STORE, "readwrite");
    transaction.objectStore(DOCUMENTS_OBJECT_STORE).put(document);
    try {
      await transactionDone(transaction);
    } catch (error) {
      if (isQuotaError(error)) throw new LibraryQuotaError();
      throw error;
    }
    return document;
  }

  async restore(id: string, revisionId: string): Promise<LocalDocument> {
    const document = await this.get(id);
    const revision = document?.revisions.find((item) => item.id === revisionId);
    if (!document || !revision) throw new Error("That saved version is no longer available.");
    return this.save({
      id: document.id,
      title: revision.title,
      sourceFilename: document.sourceFilename,
      category: revision.category,
      categoryOrigin: document.categoryOrigin,
      tags: revision.tags ?? [],
      markdown: revision.markdown,
    });
  }

  async delete(id: string): Promise<void> {
    await this.open();
    const transaction = this.database!.transaction(DOCUMENTS_OBJECT_STORE, "readwrite");
    transaction.objectStore(DOCUMENTS_OBJECT_STORE).delete(id);
    await transactionDone(transaction);
  }

  /** Removes a single saved revision; the document and its other revisions remain. */
  async deleteRevision(documentId: string, revisionId: string): Promise<void> {
    const document = await this.get(documentId);
    if (!document) throw new Error("That saved document is no longer available.");
    if (!document.revisions.some((revision) => revision.id === revisionId)) {
      throw new Error("That saved version is no longer available.");
    }
    const updated: LocalDocument = {
      ...document,
      revisions: document.revisions.filter((revision) => revision.id !== revisionId),
    };
    await this.open();
    const transaction = this.database!.transaction(DOCUMENTS_OBJECT_STORE, "readwrite");
    transaction.objectStore(DOCUMENTS_OBJECT_STORE).put(updated);
    try {
      await transactionDone(transaction);
    } catch (error) {
      if (isQuotaError(error)) throw new LibraryQuotaError();
      throw error;
    }
  }

  /** Best-effort storage usage for the origin; null when the API is unavailable. */
  async storageEstimate(): Promise<{ usage: number; quota: number } | null> {
    try {
      if (!navigator.storage?.estimate) return null;
      const estimate = await navigator.storage.estimate();
      if (typeof estimate.usage !== "number" || typeof estimate.quota !== "number") return null;
      return { usage: estimate.usage, quota: estimate.quota };
    } catch {
      return null;
    }
  }

  async clear(): Promise<void> {
    await this.open();
    const transaction = this.database!.transaction(DOCUMENTS_OBJECT_STORE, "readwrite");
    transaction.objectStore(DOCUMENTS_OBJECT_STORE).clear();
    await transactionDone(transaction);
  }
}
