import { element } from "../shell";

// The browser fires `beforeinstallprompt` when the app meets installability
// criteria (a service worker with a fetch handler, a manifest with icons, and
// a secure context). The event is not in the standard TypeScript DOM lib, so
// the two members the app uses are declared here.
type InstallPromptEvent = Event & {
  prompt: () => Promise<void>;
  userChoice: Promise<{ outcome: "accepted" | "dismissed" }>;
};

let installPromptEvent: InstallPromptEvent | null = null;

export function initializePwa(): void {
  initializeNetworkStatus();
  // The service worker, update lifecycle and install prompt are only wired in
  // the production build. The dev server serves the app without a service
  // worker so hot module replacement is not intercepted.
  if (!import.meta.env.PROD) return;
  if (!("serviceWorker" in navigator)) return;
  void registerServiceWorker();
}

function initializeNetworkStatus(): void {
  const update = (): void => {
    const pill = element<HTMLElement>("network-status");
    const offline = !navigator.onLine;
    pill.classList.toggle("offline", offline);
    element<HTMLElement>("network-status-text").textContent = offline ? "Offline" : "Online";
  };
  window.addEventListener("online", update);
  window.addEventListener("offline", update);
  update();
}

async function registerServiceWorker(): Promise<void> {
  try {
    const registration = await navigator.serviceWorker.register(`${import.meta.env.BASE_URL}sw.js`, {
      scope: import.meta.env.BASE_URL,
    });
    watchForUpdates(registration);
    watchForInstallPrompt();
  } catch {
    // A failed registration (e.g. the script is unavailable) must not break the
    // workspace; the app still works online without an offline shell.
  }
}

function watchForUpdates(registration: ServiceWorkerRegistration): void {
  registration.addEventListener("updatefound", () => {
    const installing = registration.installing;
    if (!installing) return;
    installing.addEventListener("statechange", () => {
      // Only surface an update when a controller already exists: on the first
      // install there is nothing to update, and silently replacing the page
      // would interrupt an active OCR job.
      if (installing.state === "installed" && navigator.serviceWorker.controller) {
        showUpdateNotice(registration);
      }
    });
  });
}

function showUpdateNotice(registration: ServiceWorkerRegistration): void {
  const notice = element<HTMLElement>("update-notice");
  notice.hidden = false;
  element<HTMLButtonElement>("update-reload").addEventListener("click", () => {
    // Ask the waiting worker to take control, then reload once it does. The
    // worker calls skipWaiting + clients.claim in response to this message, so
    // the reload is user-initiated rather than silent.
    navigator.serviceWorker.addEventListener("controllerchange", () => {
      window.location.reload();
    }, { once: true });
    registration.waiting?.postMessage({ type: "clearocr-skip-waiting" });
  });
}

function watchForInstallPrompt(): void {
  window.addEventListener("beforeinstallprompt", (event) => {
    event.preventDefault();
    installPromptEvent = event as InstallPromptEvent;
    element<HTMLElement>("install-app-row").hidden = false;
  });
  window.addEventListener("appinstalled", () => {
    installPromptEvent = null;
    element<HTMLElement>("install-app-row").hidden = true;
  });
  element<HTMLButtonElement>("install-app").addEventListener("click", () => {
    const promptEvent = installPromptEvent;
    if (!promptEvent) return;
    void promptEvent.prompt();
    void promptEvent.userChoice.then((choice) => {
      if (choice.outcome === "accepted") {
        element<HTMLElement>("install-app-row").hidden = true;
      }
      installPromptEvent = null;
    });
  });
}