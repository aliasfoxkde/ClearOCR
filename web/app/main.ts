import { initializeLocalQueue } from "./features/local-queue";
import { initializeShell, element } from "./shell";

initializeShell(() => {
  const runButton = element<HTMLButtonElement>("recognize-button");
  if (!runButton.disabled) runButton.click();
});
initializeLocalQueue();
