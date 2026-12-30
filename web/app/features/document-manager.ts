import {
  DOCUMENT_CATEGORIES,
  LocalDocumentLibrary,
  MAX_DOCUMENT_TAGS,
  MAX_TAG_LENGTH,
  isLibraryEnabled,
  normalizeTags,
  setLibraryEnabled,
  suggestCategory,
  titleFromFilename,
  type DocumentCategory,
  type DocumentDraft,
  type LocalDocument,
} from "./document-library";
import {
  buildHistoryIndex,
  exportHistoryResults,
  searchHistory,
  type HistoryEntry,
  type HistoryFilters,
  type HistoryIndex,
  type HistoryLocator,
  type HistorySearchResult,
} from "./history-search";

const library = new LocalDocumentLibrary();
let documents: LocalDocument[] = [];
let selectedId: string | null = null;
let sourceFilename: string | null = null;
let categoryOrigin: "filename" | "manual" = "manual";
let draftTags: string[] = [];
let lastHistoryResults: HistorySearchResult[] = [];
/**
 * Cached search index for the History view. Rebuilding the inverted index
 * costs ~1s on a large library (see experiments/history-search-benchmark),
 * so it is built once per `documents` refresh and reused across keystrokes
 * and filter changes. Invalidated whenever `documents` is reassigned.
 */
let historyIndexCache: { source: LocalDocument[]; index: HistoryIndex } | null = null;

function historyIndex(): HistoryIndex {
  if (!historyIndexCache || historyIndexCache.source !== documents) {
    historyIndexCache = { source: documents, index: buildHistoryIndex(historyEntries()) };
  }
  return historyIndexCache.index;
}

function byId<T extends HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing document manager element: ${id}`);
  return node as T;
}

function markdownText(): string { return byId<HTMLTextAreaElement>("markdown-editor").value; }
function titleText(): string { return byId<HTMLInputElement>("document-title").value; }
function categoryValue(): DocumentCategory { return byId<HTMLSelectElement>("document-category").value as DocumentCategory; }

function formatDate(value: string): string {
  return new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" }).format(new Date(value));
}

function setStatus(message: string, isError = false): void {
  const status = byId<HTMLElement>("editor-save-state");
  status.textContent = message;
  status.classList.toggle("error", isError);
}

function setDirty(dirty: boolean): void {
  setStatus(dirty ? "Unsaved changes" : "Saved locally");
  byId<HTMLButtonElement>("save-document").disabled = !dirty;
}

function drawTags(): void {
  const root = byId<HTMLElement>("document-tags");
  root.replaceChildren();
  for (const tag of draftTags) {
    const item = document.createElement("li");
    const label = document.createElement("span");
    label.textContent = tag;
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "tag-remove";
    remove.dataset.removeTag = tag;
    remove.setAttribute("aria-label", `Remove tag ${tag}`);
    remove.textContent = "×";
    item.append(label, remove);
    root.append(item);
  }
  byId<HTMLElement>("tag-count").textContent = `${draftTags.length}/${MAX_DOCUMENT_TAGS}`;
}

function addTag(): void {
  const input = byId<HTMLInputElement>("tag-input");
  const value = input.value.trim().replace(/\s+/g, " ");
  if (!value) return;
  if (value.length > MAX_TAG_LENGTH) {
    setStatus(`Tags can be up to ${MAX_TAG_LENGTH} characters.`, true);
    return;
  }
  const next = normalizeTags([...draftTags, value]);
  if (next.length === draftTags.length) {
    setStatus("That tag is already present.", true);
    return;
  }
  if (next.length > MAX_DOCUMENT_TAGS) {
    setStatus(`Keep this document to ${MAX_DOCUMENT_TAGS} tags or fewer.`, true);
    return;
  }
  draftTags = next;
  input.value = "";
  drawTags();
  setDirty(true);
}

function setMetadata(documentRecord: LocalDocument): void {
  byId<HTMLElement>("category-origin").textContent = documentRecord.categoryOrigin === "filename"
    ? "Suggested from filename · editable"
    : "Set by you";
  byId<HTMLElement>("created-at").textContent = formatDate(documentRecord.createdAt);
  byId<HTMLElement>("updated-at").textContent = formatDate(documentRecord.updatedAt);
}

function appendInlineMarkdown(parent: HTMLElement, line: string): void {
  const token = /(\*\*[^*]+\*\*|\*[^*]+\*|`[^`]+`)/g;
  let cursor = 0;
  for (const match of line.matchAll(token)) {
    const index = match.index ?? 0;
    parent.append(document.createTextNode(line.slice(cursor, index)));
    const value = match[0];
    const content = value.slice(value.startsWith("**") ? 2 : 1, value.startsWith("**") ? -2 : -1);
    const node = document.createElement(value.startsWith("**") ? "strong" : value.startsWith("*") ? "em" : "code");
    node.textContent = content;
    parent.append(node);
    cursor = index + value.length;
  }
  parent.append(document.createTextNode(line.slice(cursor)));
}

function renderMarkdown(target: HTMLElement, markdown: string): void {
  target.replaceChildren();
  let paragraph: string[] = [];
  let list: HTMLUListElement | null = null;
  const flushParagraph = () => {
    if (paragraph.length) {
      const node = document.createElement("p");
      appendInlineMarkdown(node, paragraph.join(" "));
      target.append(node);
      paragraph = [];
    }
  };
  const closeList = () => { list = null; };

  for (const rawLine of markdown.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) { flushParagraph(); closeList(); continue; }
    const heading = /^(#{1,3})\s+(.+)$/.exec(line);
    if (heading) {
      flushParagraph(); closeList();
      const node = document.createElement(`h${heading[1].length}`);
      appendInlineMarkdown(node, heading[2]);
      target.append(node);
    } else if (line.startsWith("> ")) {
      flushParagraph(); closeList();
      const node = document.createElement("blockquote");
      appendInlineMarkdown(node, line.slice(2));
      target.append(node);
    } else if (/^[-*]\s+/.test(line)) {
      flushParagraph();
      list ??= document.createElement("ul");
      if (!list.isConnected) target.append(list);
      const item = document.createElement("li");
      appendInlineMarkdown(item, line.replace(/^[-*]\s+/, ""));
      list.append(item);
    } else {
      closeList();
      paragraph.push(line);
    }
  }
  flushParagraph();
}

function draftFromEditor(): DocumentDraft {
  return {
    id: selectedId ?? undefined,
    title: titleText(),
    sourceFilename,
    category: categoryValue(),
    categoryOrigin,
    tags: draftTags,
    markdown: markdownText(),
  };
}

function openEditor(documentRecord: LocalDocument): void {
  selectedId = documentRecord.id;
  sourceFilename = documentRecord.sourceFilename;
  categoryOrigin = documentRecord.categoryOrigin;
  draftTags = [...(documentRecord.tags ?? [])];
  byId<HTMLInputElement>("document-title").value = documentRecord.title;
  byId<HTMLSelectElement>("document-category").value = documentRecord.category;
  byId<HTMLTextAreaElement>("markdown-editor").value = documentRecord.markdown;
  byId<HTMLElement>("filename-label").textContent = documentRecord.sourceFilename ? `Source filename: ${documentRecord.sourceFilename}` : "Markdown document";
  setMetadata(documentRecord);
  drawTags();
  byId<HTMLElement>("editor-provenance").textContent = documentRecord.sourceFilename
    ? "Only the filename is retained. The source file itself stays outside this library."
    : "Saved Markdown is stored locally in this browser.";
  byId<HTMLElement>("editor-empty").hidden = true;
  byId<HTMLElement>("editor-form").hidden = false;
  setDirty(false);
  renderMarkdown(byId<HTMLElement>("markdown-preview-content"), documentRecord.markdown);
  drawDocumentList();
}

function drawDocumentList(): void {
  const root = byId<HTMLElement>("document-list");
  const query = byId<HTMLInputElement>("document-search").value.trim().toLocaleLowerCase();
  const visible = documents.filter((item) => `${item.title} ${item.sourceFilename ?? ""} ${item.category} ${(item.tags ?? []).join(" ")}`.toLocaleLowerCase().includes(query));
  root.replaceChildren();
  if (!visible.length) {
    const empty = document.createElement("p");
    empty.className = "document-list-empty";
    empty.textContent = query ? "No matching documents." : "Your library is empty. Create a document or import text.";
    root.append(empty);
    return;
  }
  for (const item of visible) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = `document-list-item${item.id === selectedId ? " selected" : ""}`;
    button.dataset.documentId = item.id;
    const title = document.createElement("strong");
    title.textContent = item.title;
    const category = document.createElement("span");
    category.className = "document-list-category";
    category.textContent = item.category;
    const tags = document.createElement("span");
    tags.className = "document-list-tags";
    tags.textContent = (item.tags ?? []).map((tag) => `#${tag}`).join(" ");
    const updated = document.createElement("time");
    updated.dateTime = item.updatedAt;
    updated.textContent = formatDate(item.updatedAt);
    button.append(title, category, tags, updated);
    root.append(button);
  }
}

function historyEntries(): HistoryEntry[] {
  return documents.flatMap((item) => [
    {
      documentId: item.id,
      revisionId: null,
      isCurrent: true,
      title: item.title,
      category: item.category,
      tags: item.tags ?? [],
      sourceFilename: item.sourceFilename,
      markdown: item.markdown,
      savedAt: item.updatedAt,
    },
    ...item.revisions.map((revision) => ({
      documentId: item.id,
      revisionId: revision.id,
      isCurrent: false,
      title: revision.title,
      category: revision.category,
      tags: revision.tags ?? [],
      sourceFilename: item.sourceFilename,
      markdown: revision.markdown,
      savedAt: revision.savedAt,
    })),
  ]).sort((left, right) => right.savedAt.localeCompare(left.savedAt));
}

function historyFilters(): HistoryFilters {
  const category = byId<HTMLSelectElement>("history-filter-category").value;
  const tag = byId<HTMLInputElement>("history-filter-tag").value.trim();
  const from = byId<HTMLInputElement>("history-filter-from").value;
  const to = byId<HTMLInputElement>("history-filter-to").value;
  return {
    ...(category ? { category } : {}),
    ...(tag ? { tag } : {}),
    ...(from ? { from } : {}),
    ...(to ? { to } : {}),
  };
}

function historyQuery(): string {
  return byId<HTMLInputElement>("history-search").value.trim();
}

function historySearchActiveNow(): boolean {
  return historyQuery().length > 0 || Object.values(historyFilters()).some(Boolean);
}

function locatorLabel(locator: HistoryLocator): string {
  if (locator.field === "content") return `Line ${locator.line}, column ${locator.column}`;
  return locator.field === "title" ? "Title match" : locator.field === "tag" ? "Tag match" : "Category match";
}

function drawHistoryResults(results: HistorySearchResult[]): void {
  const root = byId<HTMLElement>("history-results");
  root.replaceChildren();
  if (!results.length) {
    const empty = document.createElement("p");
    empty.className = "history-results-empty";
    empty.textContent = "No saved versions match this search.";
    root.append(empty);
    return;
  }
  for (const result of results) {
    const { entry } = result;
    const row = document.createElement("article");
    row.className = "history-row history-result-row";
    const copy = document.createElement("div");
    const title = document.createElement("h2");
    title.textContent = entry.title;
    const metadata = document.createElement("p");
    metadata.textContent = `${entry.category} · ${formatDate(entry.savedAt)}${entry.tags.length ? ` · ${entry.tags.map((tag) => `#${tag}`).join(" ")}` : ""}${entry.isCurrent ? " · Current version" : " · Previous version"}${entry.sourceFilename ? ` · Source: ${entry.sourceFilename}` : ""}`;
    const excerpt = document.createElement("p");
    excerpt.className = "history-excerpt";
    excerpt.textContent = entry.markdown.trim().slice(0, 180) || "No text content";
    copy.append(title, metadata, excerpt);
    if (result.locators.length) {
      const locatorList = document.createElement("ul");
      locatorList.className = "history-locators";
      for (const locator of result.locators.slice(0, 6)) {
        const item = document.createElement("li");
        item.textContent = `${locatorLabel(locator)}: ${locator.snippet}`;
        locatorList.append(item);
      }
      if (result.locators.length > 6) {
        const more = document.createElement("li");
        more.className = "history-locator-more";
        more.textContent = `+${result.locators.length - 6} more matches`;
        locatorList.append(more);
      }
      copy.append(locatorList);
    }
    const actions = document.createElement("div");
    actions.className = "history-actions";
    const open = document.createElement("button");
    open.type = "button";
    open.className = "secondary-button";
    open.textContent = "Open document";
    open.addEventListener("click", () => { void openById(entry.documentId); });
    actions.append(open);
    if (!entry.isCurrent && entry.revisionId) {
      const restore = document.createElement("button");
      restore.type = "button";
      restore.className = "secondary-button";
      restore.textContent = "Restore this version";
      restore.addEventListener("click", () => { void restoreVersion(entry.documentId, entry.revisionId!); });
      actions.append(restore);
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "text-button danger-text";
      remove.textContent = "Delete version";
      remove.addEventListener("click", () => { void deleteRevision(entry.documentId, entry.revisionId!); });
      actions.append(remove);
    }
    row.append(copy, actions);
    root.append(row);
  }
}

async function deleteRevision(documentId: string, revisionId: string): Promise<void> {
  if (!window.confirm("Delete this saved version? The document and its other versions remain.")) return;
  try {
    await library.deleteRevision(documentId, revisionId);
    await refresh();
  } catch (error) { showError(error); }
}

function exportHistory(): void {
  const query = historyQuery();
  const filters = historyFilters();
  const json = exportHistoryResults(lastHistoryResults, query, filters);
  const blob = new Blob([json], { type: "application/json;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = "clearocr-history-search.json";
  anchor.click();
  URL.revokeObjectURL(url);
}

function drawHistory(): void {
  const root = byId<HTMLElement>("history-list");
  const resultsRoot = byId<HTMLElement>("history-results");
  const entries = historyEntries();
  root.replaceChildren();
  resultsRoot.replaceChildren();
  const searching = historySearchActiveNow();
  byId<HTMLElement>("history-toolbar").hidden = !isLibraryEnabled();
  byId<HTMLElement>("history-count").textContent = `${entries.length} saved ${entries.length === 1 ? "version" : "versions"}`;
  byId<HTMLElement>("history-empty").hidden = entries.length > 0 || !isLibraryEnabled();
  if (!isLibraryEnabled()) {
    byId<HTMLElement>("history-storage").hidden = true;
    resultsRoot.hidden = true;
    return;
  }
  void library.storageEstimate().then((estimate) => {
    const pill = byId<HTMLElement>("history-storage");
    if (!estimate || !estimate.quota) { pill.hidden = true; return; }
    const usedMb = (estimate.usage / 1_048_576).toFixed(1);
    const quotaMb = (estimate.quota / 1_048_576).toFixed(0);
    pill.textContent = `Local storage: ${usedMb} MB of about ${quotaMb} MB used`;
    pill.hidden = false;
  }).catch(() => { byId<HTMLElement>("history-storage").hidden = true; });

  if (searching) {
    const results = searchHistory(historyIndex(), historyQuery(), historyFilters());
    lastHistoryResults = results;
    resultsRoot.hidden = false;
    drawHistoryResults(results);
    byId<HTMLElement>("history-count").textContent = `${results.length} ${results.length === 1 ? "match" : "matches"}`;
    return;
  }
  lastHistoryResults = [];
  resultsRoot.hidden = true;
  for (const entry of entries) {
    const row = document.createElement("article");
    row.className = "history-row";
    const copy = document.createElement("div");
    const title = document.createElement("h2");
    title.textContent = entry.title;
    const metadata = document.createElement("p");
    metadata.textContent = `${entry.category} · ${formatDate(entry.savedAt)}${entry.tags.length ? ` · ${entry.tags.map((tag) => `#${tag}`).join(" ")}` : ""}${entry.isCurrent ? " · Current version" : " · Previous version"}`;
    const excerpt = document.createElement("p");
    excerpt.className = "history-excerpt";
    excerpt.textContent = entry.markdown.trim().slice(0, 180) || "No text content";
    copy.append(title, metadata, excerpt);
    const actions = document.createElement("div");
    actions.className = "history-actions";
    if (entry.isCurrent) {
      const open = document.createElement("button");
      open.type = "button";
      open.className = "secondary-button";
      open.textContent = "Open document";
      open.addEventListener("click", () => { void openById(entry.documentId); });
      actions.append(open);
    } else {
      const restore = document.createElement("button");
      restore.type = "button";
      restore.className = "secondary-button";
      restore.textContent = "Restore this version";
      restore.addEventListener("click", () => { void restoreVersion(entry.documentId, entry.revisionId!); });
      actions.append(restore);
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "text-button danger-text";
      remove.textContent = "Delete version";
      remove.addEventListener("click", () => { void deleteRevision(entry.documentId, entry.revisionId!); });
      actions.append(remove);
    }
    row.append(copy, actions);
    root.append(row);
  }
}

async function refresh(): Promise<void> {
  if (!isLibraryEnabled()) {
    byId<HTMLElement>("library-consent").hidden = false;
    byId<HTMLElement>("library-layout").hidden = true;
    byId<HTMLElement>("history-consent").hidden = false;
    byId<HTMLElement>("history-list").replaceChildren();
    byId<HTMLElement>("history-empty").hidden = true;
    return;
  }
  documents = await library.list();
  byId<HTMLElement>("library-consent").hidden = true;
  byId<HTMLElement>("library-layout").hidden = false;
  byId<HTMLElement>("history-consent").hidden = true;
  drawDocumentList();
  drawHistory();
}

async function openById(id: string): Promise<void> {
  const documentRecord = documents.find((item) => item.id === id) ?? await library.get(id);
  if (documentRecord) {
    openEditor(documentRecord);
    document.querySelector<HTMLElement>('[data-view="documents"]')?.click();
  }
}

async function createDraft(title: string, source: string | null, markdown: string): Promise<void> {
  const category = source ? suggestCategory(source) : "Uncategorized";
  categoryOrigin = source ? "filename" : "manual";
  draftTags = [];
  sourceFilename = source;
  const saved = await library.save({ title, sourceFilename: source, category, categoryOrigin, markdown });
  await refresh();
  openEditor(saved);
  document.querySelector<HTMLElement>('[data-view="documents"]')?.click();
}

function startBlankDocument(): void {
  selectedId = null;
  sourceFilename = null;
  categoryOrigin = "manual";
  draftTags = [];
  byId<HTMLInputElement>("document-title").value = "Untitled document";
  byId<HTMLSelectElement>("document-category").value = "Uncategorized";
  byId<HTMLTextAreaElement>("markdown-editor").value = "# Untitled document\n\nAdd notes, paste converted text, or organize a source reference here.\n\n> Experimental on-device OCR runs in the Workspace; PDF pages are not connected to OCR yet.";
  byId<HTMLElement>("filename-label").textContent = "Markdown document";
  byId<HTMLElement>("category-origin").textContent = "Set by you";
  byId<HTMLElement>("created-at").textContent = "Not saved yet";
  byId<HTMLElement>("updated-at").textContent = "Not saved yet";
  drawTags();
  byId<HTMLElement>("editor-provenance").textContent = "This draft is not stored until you choose Save.";
  byId<HTMLElement>("editor-empty").hidden = true;
  byId<HTMLElement>("editor-form").hidden = false;
  renderMarkdown(byId<HTMLElement>("markdown-preview-content"), markdownText());
  setDirty(true);
}

function exportDraft(extension: "md" | "txt"): void {
  const markdown = markdownText();
  const content = extension === "txt"
    ? markdown.replace(/^#{1,6}\s+/gm, "").replace(/^[-*]\s+/gm, "• ").replace(/\*\*([^*]+)\*\*/g, "$1").replace(/\*([^*]+)\*/g, "$1").replace(/`([^`]+)`/g, "$1")
    : markdown;
  const blob = new Blob([content], { type: extension === "md" ? "text/markdown;charset=utf-8" : "text/plain;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `${titleText().trim() || "clearocr-document"}.${extension}`;
  anchor.click();
  URL.revokeObjectURL(url);
}

async function restoreVersion(documentId: string, revisionId: string): Promise<void> {
  const restored = await library.restore(documentId, revisionId);
  await refresh();
  openEditor(restored);
  document.querySelector<HTMLElement>('[data-view="documents"]')?.click();
}

function insertMarkdown(kind: string): void {
  const textarea = byId<HTMLTextAreaElement>("markdown-editor");
  const start = textarea.selectionStart;
  const end = textarea.selectionEnd;
  const selected = textarea.value.slice(start, end) || "text";
  const wraps: Record<string, [string, string]> = {
    bold: ["**", "**"], italic: ["*", "*"], code: ["`", "`"],
  };
  const linePrefixes: Record<string, string> = { heading: "## ", list: "- " };
  const wrap = wraps[kind];
  const prefix = linePrefixes[kind];
  const replacement = wrap ? `${wrap[0]}${selected}${wrap[1]}` : `${prefix ?? ""}${selected}`;
  textarea.setRangeText(replacement, start, end, "select");
  textarea.dispatchEvent(new Event("input", { bubbles: true }));
  textarea.focus();
}

function showError(error: unknown): void {
  setStatus(error instanceof Error ? error.message : "The local library could not be updated.", true);
}

export function initializeDocumentManager(): void {
  if (!window.indexedDB) {
    byId<HTMLElement>("library-consent").textContent = "This browser does not support local document storage.";
    byId<HTMLButtonElement>("enable-library").disabled = true;
    byId<HTMLButtonElement>("enable-history").disabled = true;
    return;
  }
  const select = byId<HTMLSelectElement>("document-category");
  select.replaceChildren();
  for (const category of DOCUMENT_CATEGORIES) {
    const option = document.createElement("option");
    option.value = category;
    option.textContent = category;
    select.append(option);
  }
  for (const selector of ["enable-library", "enable-history"]) {
    byId<HTMLButtonElement>(selector).addEventListener("click", () => {
      setLibraryEnabled(true);
      void refresh().catch(showError);
    });
  }
  const categoryFilter = byId<HTMLSelectElement>("history-filter-category");
  const allCategories = document.createElement("option");
  allCategories.value = "";
  allCategories.textContent = "All categories";
  categoryFilter.replaceChildren(allCategories);
  for (const category of DOCUMENT_CATEGORIES) {
    const option = document.createElement("option");
    option.value = category;
    option.textContent = category;
    categoryFilter.append(option);
  }
  for (const id of ["history-search", "history-filter-tag"]) {
    byId<HTMLInputElement>(id).addEventListener("input", () => { drawHistory(); });
  }
  for (const id of ["history-filter-category", "history-filter-from", "history-filter-to"]) {
    byId<HTMLElement>(id).addEventListener("change", () => { drawHistory(); });
  }
  byId<HTMLButtonElement>("history-clear-filters").addEventListener("click", () => {
    byId<HTMLInputElement>("history-search").value = "";
    byId<HTMLInputElement>("history-filter-tag").value = "";
    byId<HTMLInputElement>("history-filter-from").value = "";
    byId<HTMLInputElement>("history-filter-to").value = "";
    categoryFilter.value = "";
    drawHistory();
  });
  byId<HTMLButtonElement>("history-export").addEventListener("click", exportHistory);
  byId<HTMLButtonElement>("new-document").addEventListener("click", () => {
    if (isLibraryEnabled()) startBlankDocument();
    else document.querySelector<HTMLElement>('[data-view="documents"]')?.click();
  });
  byId<HTMLButtonElement>("save-document").addEventListener("click", async () => {
    try {
      const saved = await library.save(draftFromEditor());
      await refresh();
      openEditor(saved);
    } catch (error) { showError(error); }
  });
  for (const id of ["document-title", "markdown-editor"]) {
    byId<HTMLElement>(id).addEventListener("input", () => {
      setDirty(true);
      renderMarkdown(byId<HTMLElement>("markdown-preview-content"), markdownText());
    });
  }
  select.addEventListener("change", () => {
    categoryOrigin = "manual";
    byId<HTMLElement>("category-origin").textContent = "Set by you";
    setDirty(true);
  });
  byId<HTMLButtonElement>("add-tag").addEventListener("click", addTag);
  byId<HTMLInputElement>("tag-input").addEventListener("keydown", (event) => {
    if (event.key === "Enter") { event.preventDefault(); addTag(); }
  });
  byId<HTMLElement>("document-tags").addEventListener("click", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const button = target.closest<HTMLButtonElement>("[data-remove-tag]");
    const tag = button?.dataset.removeTag;
    if (!tag) return;
    draftTags = draftTags.filter((item) => item !== tag);
    drawTags();
    setDirty(true);
  });
  byId<HTMLInputElement>("document-search").addEventListener("input", drawDocumentList);
  byId<HTMLElement>("document-list").addEventListener("click", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const button = target.closest<HTMLButtonElement>("[data-document-id]");
    if (button?.dataset.documentId) void openById(button.dataset.documentId);
  });
  byId<HTMLButtonElement>("delete-document").addEventListener("click", async () => {
    if (!selectedId || !window.confirm("Delete this locally saved document and its revision history?")) return;
    try {
      await library.delete(selectedId);
      selectedId = null;
      byId<HTMLElement>("editor-form").hidden = true;
      byId<HTMLElement>("editor-empty").hidden = false;
      await refresh();
    } catch (error) { showError(error); }
  });
  byId<HTMLButtonElement>("clear-library").addEventListener("click", async () => {
    if (!window.confirm("Delete all saved documents and revision history from this browser?")) return;
    try {
      await library.clear();
      documents = [];
      selectedId = null;
      byId<HTMLElement>("editor-form").hidden = true;
      byId<HTMLElement>("editor-empty").hidden = false;
      await refresh();
    } catch (error) { showError(error); }
  });
  byId<HTMLButtonElement>("clear-library-settings").addEventListener("click", async () => {
    if (!isLibraryEnabled() || !window.confirm("Disable local saving and erase all saved documents and revision history from this browser?")) return;
    try {
      await library.clear();
      library.close();
      setLibraryEnabled(false);
      documents = [];
      selectedId = null;
      byId<HTMLElement>("editor-form").hidden = true;
      byId<HTMLElement>("editor-empty").hidden = false;
      await refresh();
    } catch (error) { showError(error); }
  });
  byId<HTMLButtonElement>("export-document").addEventListener("click", () => exportDraft("md"));
  byId<HTMLButtonElement>("export-text").addEventListener("click", () => exportDraft("txt"));
  document.querySelectorAll<HTMLButtonElement>("[data-markdown]").forEach((button) => {
    button.addEventListener("click", () => { if (button.dataset.markdown) insertMarkdown(button.dataset.markdown); });
  });
  byId<HTMLInputElement>("markdown-import").addEventListener("change", async (event) => {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    try {
      if (file.size > 1_000_000) throw new Error("Text imports are limited to 1 MB.");
      const markdown = await file.text();
      await createDraft(titleFromFilename(file.name), file.name, markdown);
    } catch (error) { showError(error); }
    (event.currentTarget as HTMLInputElement).value = "";
  });
  byId<HTMLButtonElement>("add-source-reference").addEventListener("click", () => byId<HTMLInputElement>("source-reference-input").click());
  byId<HTMLInputElement>("source-reference-input").addEventListener("change", async (event) => {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    try {
      const title = titleFromFilename(file.name);
      await createDraft(title, file.name, `# ${title}\n\n- Source file: ${file.name}\n- Added: ${new Date().toLocaleString()}\n- Category suggested from filename: ${suggestCategory(file.name)}\n\nThis is a filename-only source reference. The original file is not copied into the library, and OCR has not generated text for this document.`);
    } catch (error) { showError(error); }
    (event.currentTarget as HTMLInputElement).value = "";
  });
  void refresh().catch(showError);
}
