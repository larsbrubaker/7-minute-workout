// Vite config for the 7-Minute Workout page.
//
// GitHub Pages serves it at https://larsbrubaker.github.io/7-minute-workout/, so asset paths are
// relative (`./`), which works both there and under `vite dev`. The voices-index plugin lists
// the recorded voice packs in public/voices/ as voices/index.json (see voices-index.ts).
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import { voicesIndex } from "./voices-index";

const publicDir = fileURLToPath(new URL("./public", import.meta.url));

export default defineConfig({
  base: "./",
  plugins: [voicesIndex(publicDir)],
  // Stamped into the bundle and appended to the wasm-pack asset URLs in main.ts: the pkg/ files
  // keep stable names, so without this a phone keeps a stale cached wasm after a deploy.
  define: {
    __BUILD_ID__: JSON.stringify(Date.now().toString(36)),
  },
  // `host: true` so a phone on the same Wi-Fi can open the dev server.
  server: { host: true },
  preview: { host: true },
});
