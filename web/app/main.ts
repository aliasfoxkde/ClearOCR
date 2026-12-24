import { initializeLocalQueue } from "./features/local-queue";
import { initializePdfIntake } from "./features/pdf-intake";
import { initializeShell, element } from "./shell";

initializeShell(() => {
  const runButton = element<HTMLButtonElement>("recognize-button");
  if (!runButton.disabled) runButton.click();
});
initializeLocalQueue();
initializePdfIntake();
