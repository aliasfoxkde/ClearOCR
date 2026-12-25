import init, { recognize_image_prepared_with_rotation } from "../../pkg/clearocr_wasm.js";

type RecognizeRequest = {
  id: number;
  bytes: ArrayBuffer;
  minScore: number;
  brightness: number;
  contrast: number;
  threshold: number;
  rotationDegrees: number;
};

type RecognizeResponse = {
  id: number;
  document?: unknown;
  error?: string;
};

type WorkerScope = {
  onmessage: ((event: MessageEvent<RecognizeRequest>) => void) | null;
  postMessage: (message: RecognizeResponse) => void;
};

const scope = self as unknown as WorkerScope;
let initialized: Promise<unknown> | undefined;

scope.onmessage = (event: MessageEvent<RecognizeRequest>): void => {
  void recognize(event.data);
};

async function recognize(request: RecognizeRequest): Promise<void> {
  try {
    initialized ??= init();
    await initialized;
    const json = recognize_image_prepared_with_rotation(
      new Uint8Array(request.bytes),
      request.minScore,
      request.brightness,
      request.contrast,
      request.threshold,
      request.rotationDegrees,
    );
    const response: RecognizeResponse = { id: request.id, document: JSON.parse(json) as unknown };
    scope.postMessage(response);
  } catch (error) {
    const response: RecognizeResponse = {
      id: request.id,
      error: error instanceof Error ? error.message : "OCR failed in the browser worker.",
    };
    scope.postMessage(response);
  }
}
