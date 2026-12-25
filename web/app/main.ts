import { initializeLocalQueue } from "./features/local-queue";
import { initializeDocumentManager } from "./features/document-manager";
import { initializeModelManager } from "./features/model-manager";
import { initializePdfIntake } from "./features/pdf-intake";
import { initializePwa } from "./features/pwa";
import { initializeShell, element } from "./shell";
import "../shared/site-chrome.js";

initializeShell(() => {
  const runButton = element<HTMLButtonElement>("recognize-button");
  if (!runButton.disabled) runButton.click();
});
initializeLocalQueue();
initializePdfIntake();
initializeDocumentManager();
initializeModelManager();
initializePwa();
