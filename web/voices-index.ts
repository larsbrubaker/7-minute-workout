// Vite plugin: indexes the recorded voice packs in public/voices/ into voices/index.json, the
// list the app reads to offer them on Settings ▸ Voice (a browser cannot list a folder).
//
// Each folder in public/voices/ is one voice (folders starting with "_" or "." are skipped:
// _template is the example). The index lists every audio file in it, one level of exercise
// subfolders included, plus the name, description, gender and accent from its optional
// pack.json (a pack with a gender is a built-in coach the app's Gender / Accent switches pick). In
// `vite dev` the index is built on each request, so new recordings show up on a reload; in
// `vite build` it is written into the bundle. The app (workout-core/src/voice/mod.rs) works out
// which line each file is from its name.
import { readdirSync, readFileSync, statSync, existsSync } from "node:fs";
import { join } from "node:path";
import type { Plugin } from "vite";

const AUDIO = /\.(mp3|m4a|aac|ogg|oga|opus|wav|webm|flac)$/i;

interface PackEntry {
  id: string;
  name?: string;
  about?: string;
  gender?: string;
  accent?: string;
  files: string[];
}

function listAudio(dir: string, prefix: string, depth: number): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir).sort()) {
    if (entry.startsWith(".") || entry.startsWith("_")) continue;
    const full = join(dir, entry);
    const stat = statSync(full);
    if (stat.isDirectory()) {
      if (depth > 0) out.push(...listAudio(full, `${prefix}${entry}/`, depth - 1));
    } else if (AUDIO.test(entry)) {
      out.push(`${prefix}${entry}`);
    }
  }
  return out;
}

/** The index of the voice packs under `voicesDir`. */
export function buildVoiceIndex(voicesDir: string): { packs: PackEntry[] } {
  const packs: PackEntry[] = [];
  if (!existsSync(voicesDir)) return { packs };
  for (const id of readdirSync(voicesDir).sort()) {
    if (id.startsWith(".") || id.startsWith("_")) continue;
    const dir = join(voicesDir, id);
    if (!statSync(dir).isDirectory()) continue;
    const pack: PackEntry = { id, files: listAudio(dir, "", 1) };
    const meta = join(dir, "pack.json");
    if (existsSync(meta)) {
      try {
        const m = JSON.parse(readFileSync(meta, "utf8"));
        if (typeof m.name === "string") pack.name = m.name;
        if (typeof m.about === "string") pack.about = m.about;
        if (typeof m.gender === "string") pack.gender = m.gender;
        if (typeof m.accent === "string") pack.accent = m.accent;
      } catch {
        // A broken pack.json just means the folder name is shown.
      }
    }
    packs.push(pack);
  }
  return { packs };
}

export function voicesIndex(publicDir: string): Plugin {
  const voicesDir = join(publicDir, "voices");
  return {
    name: "voices-index",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if (!req.url || !/\/voices\/index\.json(\?|$)/.test(req.url)) return next();
        res.setHeader("Content-Type", "application/json");
        res.setHeader("Cache-Control", "no-cache");
        res.end(JSON.stringify(buildVoiceIndex(voicesDir)));
      });
    },
    generateBundle() {
      this.emitFile({
        type: "asset",
        fileName: "voices/index.json",
        source: JSON.stringify(buildVoiceIndex(voicesDir), null, 1),
      });
    },
  };
}
