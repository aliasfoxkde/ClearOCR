import { element } from "../shell";

export function initializePwa(): void {
  const networkStatus = element<HTMLElement>("pwa-network-status");
  const updateNotice = element<HTMLDivElement>("pwa-update-notice");
  const applyUpdate = element<HTMLButtonElement>("pwa-apply-update");
  let registration: ServiceWorkerRegistration | undefined;
  let applyUpdateRequested = false;

  const updateNetworkStatus = (): void => {
    networkStatus.textContent = navigator.onLine ? "Online" : "Offline · cached app";
    networkStatus.dataset.offline = String(!navigator.onLine);
  };
  const showUpdate = (): void => {
    updateNotice.hidden = false;
  };

  window.addEventListener("online", updateNetworkStatus);
  window.addEventListener("offline", updateNetworkStatus);
  updateNetworkStatus();

  if (!("serviceWorker" in navigator)) {
    networkStatus.textContent = "Offline cache unavailable";
    return;
  }

  void navigator.serviceWorker.register("/ClearOCR/app/service-worker.js", {
    scope: "/ClearOCR/app/",
    updateViaCache: "none",
  }).then((activeRegistration) => {
    registration = activeRegistration;
    if (registration.waiting && navigator.serviceWorker.controller) showUpdate();
    registration.addEventListener("updatefound", () => {
      const installing = registration?.installing;
      installing?.addEventListener("statechange", () => {
        if (installing.state === "installed" && navigator.serviceWorker.controller) showUpdate();
      });
    });
  }).catch(() => {
    networkStatus.textContent = "Offline cache unavailable";
  });

  applyUpdate.addEventListener("click", () => {
    const waiting = registration?.waiting;
    if (!waiting) return;
    applyUpdateRequested = true;
    waiting.postMessage({ type: "SKIP_WAITING" });
  });
  navigator.serviceWorker.addEventListener("controllerchange", () => {
    if (applyUpdateRequested) window.location.reload();
  });
}
