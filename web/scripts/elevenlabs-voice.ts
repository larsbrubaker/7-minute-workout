// Generates a recorded voice pack (public/voices/<pack>/) from an ElevenLabs voice: every line
// of public/voices/SCRIPT.csv (the coach's lines and the exercise names), each in the wordings
// coach-lines.ts gives it (plain ones as takes, funny ones as `.fun` takes the app's Humour
// switch can drop), plus the lines written for single exercises, named the way the app reads
// them (halfway.mp3, halfway.2.mp3, halfway.fun.mp3, squats/name.mp3, squats/encourage.mp3).
// The app then offers the pack on Settings ▸ Voice like an actor's recordings; see
// public/voices/README.md for the layout.
//
// The API key is read from ELEVENLABS_API_KEY. Put it in web/.env.local (git-ignored; Bun loads
// it automatically) or set it in your shell. It is never printed or written anywhere else.
//
//   cd web
//   bun scripts/elevenlabs-voice.ts --list-voices             # your voices and their ids
//   bun scripts/elevenlabs-voice.ts --list-models             # text-to-speech models
//   bun scripts/elevenlabs-voice.ts --voice <id> --pack laura --name "Laura"
//       --gender female|male [--accent British] [--about "Bright and upbeat."]
//       [--takes 1] [--model eleven_v4] [--force] [--yes]
//
// --gender and --accent (left out for an American voice) go into pack.json; the app's Gender
// and Accent switches choose between packs by them. --takes only applies to lines
// coach-lines.ts gives no wordings for.
//
// Without --yes it only prints what it would generate and how many characters (credits) that
// costs. Files that already exist are kept unless --force, so a run can be resumed or topped up
// after adding wordings. Each take uses its own seed, and later takes a little less stability,
// so they do not sound identical.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { exercises as exerciseLines, general, type Wordings } from "./coach-lines";

const API = "https://api.elevenlabs.io/v1";
const here = dirname(fileURLToPath(import.meta.url));
const voicesDir = join(here, "..", "public", "voices");

interface Line {
  /** File path without extension, relative to the pack ("halfway", "squats/name"). */
  file: string;
  say: string;
}

function args(): Map<string, string | true> {
  const out = new Map<string, string | true>();
  const argv = process.argv.slice(2);
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (!a.startsWith("--")) throw new Error(`unexpected argument ${a}`);
    const next = argv[i + 1];
    if (next !== undefined && !next.startsWith("--")) {
      out.set(a.slice(2), next);
      i++;
    } else {
      out.set(a.slice(2), true);
    }
  }
  return out;
}

function apiKey(): string {
  const key = process.env.ELEVENLABS_API_KEY;
  if (!key) {
    throw new Error(
      "ELEVENLABS_API_KEY is not set. Put ELEVENLABS_API_KEY=... in web/.env.local (git-ignored) or set it in your shell.",
    );
  }
  return key;
}

async function get(path: string): Promise<any> {
  const r = await fetch(`${API}${path}`, { headers: { "xi-api-key": apiKey() } });
  if (!r.ok) throw new Error(`GET ${path}: ${r.status} ${await r.text()}`);
  return r.json();
}

/** Parse SCRIPT.csv (quoted fields, "" escapes). */
function readScript(): Line[] {
  const text = readFileSync(join(voicesDir, "SCRIPT.csv"), "utf8");
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') {
        field += '"';
        i++;
      } else if (c === '"') {
        quoted = false;
      } else {
        field += c;
      }
    } else if (c === '"') {
      quoted = true;
    } else if (c === ",") {
      row.push(field);
      field = "";
    } else if (c === "\n" || c === "\r") {
      if (c === "\r" && text[i + 1] === "\n") i++;
      row.push(field);
      field = "";
      if (row.some((f) => f.length > 0)) rows.push(row);
      row = [];
    } else {
      field += c;
    }
  }
  if (field.length > 0 || row.length > 0) rows.push([...row, field]);
  const [header, ...body] = rows;
  const col = (name: string) => header.indexOf(name);
  return body.map((r) => ({
    file: r[col("file")],
    // The script marks lead-ins whose exercise name is recorded separately.
    say: r[col("say")].replace(/\s*\(the exercise name follows\)\s*$/, ""),
  }));
}

async function speak(
  voice: string,
  model: string,
  text: string,
  take: number,
): Promise<Uint8Array> {
  const body = {
    text,
    model_id: model,
    seed: 1000 + take * 7919,
    voice_settings: {
      stability: take === 1 ? 0.5 : 0.4,
      similarity_boost: 0.8,
      style: take === 1 ? 0.3 : 0.45,
      use_speaker_boost: true,
    },
  };
  const url = `${API}/text-to-speech/${encodeURIComponent(voice)}?output_format=mp3_44100_128`;
  for (let attempt = 1; ; attempt++) {
    const r = await fetch(url, {
      method: "POST",
      headers: { "xi-api-key": apiKey(), "Content-Type": "application/json", Accept: "audio/mpeg" },
      body: JSON.stringify(body),
    });
    if (r.ok) return new Uint8Array(await r.arrayBuffer());
    // Rate limited or busy: wait and retry a few times.
    if ((r.status === 429 || r.status >= 500) && attempt < 5) {
      await new Promise((ok) => setTimeout(ok, 1500 * attempt));
      continue;
    }
    throw new Error(`text-to-speech "${text}": ${r.status} ${await r.text()}`);
  }
}

async function main() {
  const a = args();
  if (a.has("list-voices")) {
    const { voices } = await get("/voices");
    for (const v of voices) {
      const labels = Object.values(v.labels ?? {}).join(", ");
      console.log(`${v.voice_id}  ${v.name}${labels ? `  (${labels})` : ""}`);
    }
    return;
  }
  if (a.has("list-models")) {
    const models = await get("/models");
    for (const m of models) {
      if (m.can_do_text_to_speech) console.log(`${m.model_id}  ${m.name}`);
    }
    return;
  }

  const voice = a.get("voice");
  const pack = a.get("pack");
  if (typeof voice !== "string" || typeof pack !== "string") {
    throw new Error("--voice <id> and --pack <folder> are required (see the header of this file)");
  }
  if (!/^[a-z0-9-]+$/.test(pack)) throw new Error("--pack is a folder name: lowercase letters, digits and dashes");
  const gender = a.get("gender");
  if (gender !== "female" && gender !== "male") throw new Error("--gender female|male is required");
  const accent = typeof a.get("accent") === "string" ? (a.get("accent") as string) : "";
  const takes = Number(a.get("takes") ?? 1);
  if (!Number.isInteger(takes) || takes < 1 || takes > 9) throw new Error("--takes is 1 to 9");
  const model = typeof a.get("model") === "string" ? (a.get("model") as string) : "eleven_v4";
  const force = a.has("force");

  const dir = join(voicesDir, pack);
  const jobs: { say: string; take: number; path: string }[] = [];
  /** Queue every wording of `file` (pack-relative path without extension). */
  const queue = (file: string, w: Wordings) => {
    const add = (say: string, take: number, label: string) => {
      const path = join(dir, `${file}${label}.mp3`);
      if (force || !existsSync(path)) jobs.push({ say, take, path });
    };
    (w.plain ?? []).forEach((say, i) => add(say, i + 1, i === 0 ? "" : `.${i + 1}`));
    (w.fun ?? []).forEach((say, i) => add(say, 20 + i, i === 0 ? ".fun" : `.fun-${i + 1}`));
  };
  for (const line of readScript()) {
    const isName = line.file.endsWith("/name");
    const words = isName ? undefined : general[line.file];
    // Exercise names get one take: they follow other recordings mid-sentence.
    queue(line.file, words ?? { plain: Array(isName ? 1 : takes).fill(line.say) });
  }
  for (const [exercise, lines] of Object.entries(exerciseLines)) {
    for (const [key, words] of Object.entries(lines)) queue(`${exercise}/${key}`, words);
  }
  const chars = jobs.reduce((n, j) => n + j.say.length, 0);
  console.log(
    `${jobs.length} recordings into voices/${pack}/ with model ${model}: about ${chars} characters of credit.`,
  );
  if (!a.has("yes")) {
    console.log("Nothing generated. Add --yes to generate them.");
    return;
  }

  mkdirSync(dir, { recursive: true });
  const meta = join(dir, "pack.json");
  if (!existsSync(meta) || force) {
    const name = typeof a.get("name") === "string" ? a.get("name") : pack;
    const about = typeof a.get("about") === "string" ? a.get("about") : "";
    writeFileSync(meta, JSON.stringify({ name, about, gender, accent }, null, 2) + "\n");
  }
  let done = 0;
  for (const job of jobs) {
    const audio = await speak(voice, model, job.say, job.take);
    mkdirSync(dirname(job.path), { recursive: true });
    writeFileSync(job.path, audio);
    done++;
    console.log(`[${done}/${jobs.length}] ${job.path.slice(voicesDir.length + 1)}  "${job.say}"`);
  }
  console.log(`Done. Reload the app and pick the voice on Settings > Voice.`);
}

main().catch((e) => {
  console.error(e instanceof Error ? e.message : e);
  process.exit(1);
});
