// Boot the Nyx-Pi Rune app (WebAssembly). No inline script runs on the page; this file is
// served from the same origin under `script-src 'self' 'wasm-unsafe-eval'`.
import init from './app.js';

const status = document.getElementById('status');

function plainFailure() {
  if (!status) return;
  status.hidden = false;
  status.textContent =
    'Nyx-Pi could not start: WebAssembly did not load in this browser. Use a current version of Chrome, Firefox, Edge or Safari, then reload this page.';
}

function supported() {
  try {
    if (typeof WebAssembly !== 'object' || typeof WebAssembly.instantiate !== 'function') return false;
    // Smallest valid module: the 8-byte header.
    new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]));
    return true;
  } catch (error) {
    return false;
  }
}

if (!supported()) {
  plainFailure();
} else {
  init()
    .then(() => {
      if (status) status.hidden = true;
    })
    .catch((error) => {
      console.error('Nyx-Pi failed to start', error);
      plainFailure();
    });
}
