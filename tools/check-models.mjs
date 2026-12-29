import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { basename } from "node:path";

const report = JSON.parse(readFileSync(process.argv[2], "utf8"));
assert.match(report.stt_device, process.argv[3] === "gpu" ? /^(DirectML|Vulkan|Direct3D 11)/ : /^CPU/);
const checks = new Map([
  ["01_user_example.wav", /do this first.*put these things/i],
  ["02_github_env.wav", /github\.com.*\.env\b/i],
  ["03_email.wav", /john@gmail\.com/i],
  ["04_question.wav", /^what is the capital of france\?$/i],
  ["05_correction.wav", /(?:6|six).*friday.*500\s*(?:mb|megabytes)/i],
  ["06_list.wav", /milk.*eggs.*bread.*\n.*dentist/is],
  ["07_tech.wav", /TypeScript.*PostgreSQL.*Kubernetes.*GPU/s],
  ["08_command.wav", /^write me an email.*boss.*late tomorrow/i],
  ["09_spanish.wav", null],
  ["12_spanish_q.wav", null],
  ["Eh, ¿cuál es la capital de España?", /cuál es la capital de españa\?$/i],
]);

console.log(report.stt_device, "STT startup", report.stt_load_and_warmup_ms, "ms, LLM startup", report.llm_start_ms, "ms");
for (const { file, result } of report.clips) {
  const name = basename(file);
  assert(checks.has(name), "Unexpected or duplicate input " + name);
  const pattern = checks.get(name);
  checks.delete(name);
  assert(result?.raw.trim() && result.cleaned.trim() && result.cleanup_used, "Missing output or cleanup for " + name);
  if (name.endsWith(".wav")) assert(result.audio_s > 0, "Missing audio for " + name);
  if (!pattern) {
    console.warn("REVIEW English voice reading Spanish", name, result.cleaned);
    continue;
  }
  assert.match(result.cleaned, pattern, name + " produced " + result.cleaned);
  if (name === "05_correction.wav") assert.doesNotMatch(result.cleaned, /\b(5|five)\b/i);
  console.log("PASS", name, "STT", result.stt_ms, "ms, cleanup", result.llm_ms, "ms");
}
assert.deepEqual([...checks.keys()], [], "Missing test inputs");
