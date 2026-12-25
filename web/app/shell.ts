export type View = "workspace" | "documents" | "history" | "models" | "settings";

let activeView: View = "workspace";

export function element<T extends HTMLElement>(id: string): T {
  const result = document.getElementById(id);
  if (!result) throw new Error(`Missing application element: ${id}`);
  return result as T;
}

function isView(value: string | undefined): value is View {
  return value === "workspace" || value === "documents" || value === "history" || value === "models" || value === "settings";
}

function setView(view: View): void {
  activeView = view;
  document.querySelectorAll<HTMLElement>("[data-view]").forEach((button) => {
    const selected = button.dataset.view === view;
    button.classList.toggle("active", selected);
    if (button.matches(".nav-item")) {
      if (selected) button.setAttribute("aria-current", "page");
      else button.removeAttribute("aria-current");
    }
  });
  document.querySelectorAll<HTMLElement>("[data-view-panel]").forEach((panel) => {
    const selected = panel.dataset.viewPanel === view;
    panel.hidden = !selected;
    panel.classList.toggle("active", selected);
  });
  const activePanel = document.querySelector<HTMLElement>(`[data-view-panel="${view}"]`);
  const heading = activePanel?.querySelector<HTMLElement>("h1");
  if (heading) {
    heading.setAttribute("tabindex", "-1");
    heading.focus({ preventScroll: true });
  }
  window.scrollTo({ top: 0, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
}

function toggleTheme(): void {
  const light = document.body.classList.toggle("light");
  try { window.localStorage.setItem("clearocr-preview-theme", light ? "light" : "dark"); } catch { /* Storage may be disabled. */ }
}

export function initializeShell(onRecognizeShortcut: () => void): void {
  document.querySelectorAll<HTMLElement>("[data-view]").forEach((button) => {
    button.addEventListener("click", () => { if (isView(button.dataset.view)) setView(button.dataset.view); });
  });
  document.querySelectorAll<HTMLElement>("[data-go]").forEach((button) => {
    button.addEventListener("click", () => { if (isView(button.dataset.go)) setView(button.dataset.go); });
  });
  element<HTMLButtonElement>("theme-toggle").addEventListener("click", toggleTheme);
  element<HTMLButtonElement>("theme-toggle-settings").addEventListener("click", toggleTheme);
  element<HTMLInputElement>("threshold").addEventListener("input", (event) => {
    const input = event.currentTarget;
    if (!(input instanceof HTMLInputElement)) return;
    element<HTMLOutputElement>("threshold-output").value = Number(input.value).toFixed(2);
  });
  try {
    if (window.localStorage.getItem("clearocr-preview-theme") === "light") document.body.classList.add("light");
  } catch { /* Storage may be disabled. */ }
  window.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key === "Enter" && activeView === "workspace") {
      event.preventDefault();
      onRecognizeShortcut();
    }
  });
}
