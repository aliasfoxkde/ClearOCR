// ESM wrapper for @techstark/opencv-js (UMD). In ESM, top-level `this` is
// undefined, so the UMD root binding fails; load it as a classic script
// instead and re-export the global.
const script = document.createElement("script");
script.src = "/deps/opencv.js";
await new Promise((resolve, reject) => {
  script.onload = resolve;
  script.onerror = reject;
  document.head.appendChild(script);
});
export default globalThis.cv;
