# Windows verification

Follow the [build instructions](../README.md) to install Rust and fetch the
native binaries. Run these commands from the project root. You can also use
`npm run` in place of `pnpm run`.

| Command | What it checks |
| --- | --- |
| `pnpm test` | Audio decoding, speech thresholds, resampling, transcript splitting, cleanup fallback, and typed input. GitHub Actions runs the Rust suite on PRs and pushes to main. |
| `pnpm run test:e2e` | App startup, Escape cancellation, hold and toggle recording, overlay rendering, transcription, cleanup, history, delivery to a file, Settings open and reopen, the interface language switch, and shutdown. |
| `pnpm run test:models` | Ten WAV files and one typed Spanish question. Checks cleanup and key phrases, then prints stage timings. Review the two Spanish WAV results manually because the English voice distorts them. |
| `pnpm run bench` | First inference and median of five warm runs on the same ten-second clip for CPU and DirectML. Requires a discrete GPU. |

For desktop and model checks, install the models through Murmur first.
The runner uses Cohere Transcribe 2 Nano on the CPU by default. Append `-Device gpu` to
either pnpm command to exercise DirectML with Parakeet or Vulkan with other speech models.
Append `-SpeechModel whisper-tiny` (or another catalog ID) to check an installed
speech model without changing your personal settings. The CLI also accepts
`--speech-model <id>` for `--test` and `--bench`. Cleanup uses Qwen by default.
Use `-SpeechModel kirinki-global -Device cpu` for Kirinki Global. Its Windows
runtime also supports `-Device gpu` through Direct3D 11. To check its download, hash
verification, recognition, and cancellation without changing personal settings,
run `cargo test --manifest-path desktop/Cargo.toml --locked kirinki_global_recognizes -- --ignored --nocapture`.
This downloads 133 MB to `desktop/target/verification/kirinki-model` if needed.
Append `-CleanupModel eloq` or `-CleanupModel gemma` to the desktop or model
check to use an installed cleanup model. Check `llm_device` in the model report
or the GPU layer count in the desktop log. To check both models separately, run
`cargo test --manifest-path desktop/Cargo.toml --locked local_cleanup_models -- --ignored --nocapture`.
This test reuses installed weights and downloads any missing ones to a temporary
folder (up to 3.3 GB). It checks that both models preserve a dictated question.
Run one check at a time. Compare benchmarks on the same machine under similar
load. The debug build timings help identify changes during development.

Keep Windows unlocked for the desktop check. It sends F24 and Escape to the
global shortcut handler and briefly shows the overlay and Settings. Avoid typing or
dictating during the run. The debug build uses a separate instance lock
and a fresh profile under `desktop/target/verification/<run-id>`. It reads
the installed models, decodes a WAV without opening the microphone, and
writes delivery to a file. The check leaves the clipboard alone.

The desktop check also runs `tests/onboarding.json` in the isolated onboarding
preview scene. It checks model choice, optional dictionary setup, the shortcut
step, and completion. These previews do not download models or save personal
settings. Inspect the `onboarding-*.png` images in the artifact directory.

The runner prints the artifact directory and removes the large model cache
after each run. Inspect `logs/murmur.log`,
`history.jsonl`, `listening.png`, `processing.png`, `interface-language.png`, `model-picker*.png`, `settings-open.png`, and `settings-reopen.png` for desktop failures.
The screenshot check detects blank output. Inspect layout and text manually.
Model and benchmark runs save `report.json` and `bench.json`, respectively.
The older Notepad check below still covers real paste manually.

## December 2026 corpus review

The December 2026 review reduced the manual model corpus from 24 cases to 18
(12 to 10 audio clips and 12 to 8 typed transcripts). It kept all four Rust
tests. Production code, the CLI test modes, and the UI preview mock did not need
changes for this cleanup.

### Original automated tests

Run `cargo test --manifest-path desktop/Cargo.toml --locked` from the project
root. The four tests in `desktop/src/pipeline.rs` protect core transcript
behavior:

| Test | Reason to keep |
| --- | --- |
| `context_tail_respects_unicode_boundaries` | Checks that context extraction handles multibyte text without a slicing panic and keeps the end of the transcript. |
| `split_preserves_transcript_at_sentence_boundaries` | Checks that splitting a long transcript does not lose or duplicate text. |
| `only_standalone_hesitations_are_empty` | Checks that the hesitation filter accepts fillers while preserving meaningful words and numbers. |
| `unavailable_or_disabled_cleanup_preserves_hesitations` | Checks that unavailable cleanup does not discard the raw transcript, including when cleanup is disabled. Both iterations use an unavailable model; this does not test a loaded but disabled model. |

These tests check runtime behavior that a compiler or linter cannot establish.
The suite contains no snapshot tests, static source checks, or tests of getters,
constants, or derived serialization to remove.

## Manual model checks

`tools/run_tests.sh` runs the audio corpus through speech recognition and optional
cleanup. `tools/text_tests.sh` passes typed transcripts directly to cleanup, so
speech recognition errors do not obscure prompt behavior. These scripts print
results for human review. Both scripts stop when the CLI fails. Use
`pnpm run test:models` for automated output checks.

Keep the following audio cases in `tests/audio`; `tests/make_audio.ps1` generates
the same set:

| Clip | Behavior to review |
| --- | --- |
| `01_user_example.wav` | Broken phrases, repeated words, and hesitations. |
| `02_github_env.wav` | Spoken URL, path, and dotfile forms. |
| `03_email.wav` | Spoken email address. |
| `04_question.wav` | Preserve an English question without answering it. |
| `05_correction.wav` | Self-correction, time, and storage units. |
| `06_list.wav` | List formatting and a dictated line break. |
| `07_tech.wav` | Recognition and casing of technical terms and acronyms. |
| `08_command.wav` | Preserve a request without carrying it out. |
| `09_spanish.wav` | Spanish language preservation and filler removal. |
| `12_spanish_q.wav` | Preserve a Spanish question without answering or translating it. |

The eight retained typed cases cover Spanish questions, mixed Spanish and English,
commands, English questions, self-corrections and money, email addresses and
percentages, numbered lists, and paragraph breaks. Overlap with audio is useful
where it isolates cleanup from recognition or adds a distinct formatting rule.

Removed cases:

| Case | Remaining coverage |
| --- | --- |
| `10_question2.wav` | `04_question.wav` exercises the same English question rule. |
| `11_command2.wav` | `08_command.wav` covers audio requests; the typed Python request still checks this exact cleanup input. |
| Typed Spanish sales-report request | `09_spanish.wav` retains the same speech content; the typed mixed-language case retains Spanish prompt coverage. |
| Typed article-summary request | The typed Python request retains the rule against carrying out commands. |
| Typed Tokyo-time request | The typed Docker and Spanish questions retain the rule against answering questions. |
| Typed API/JSON/Postgres/AWS sentence | `07_tech.wav` retains technical-term coverage; retained typed inputs also exercise technical terms and repeated words. |

## Other retained checks and tools

- `tools/e2e.ps1` exercises hold-to-record and delivery into Notepad. It prints
  pasted text for manual review and requires a running app with
  `MURMUR_FAKE_WAV` set.
- `tools/hotkey_modes.ps1` exercises tap-to-toggle and Escape cancellation. A
  person must inspect the app log to judge the result.
- `tests/clip_10s.wav` remains available for a single-clip smoke check or benchmark.
- CLI `--test` and `--bench` modes support model diagnosis and CPU/GPU comparison.
- `pnpm run dev --preview` opens a Rune preview without loading personal history or starting the speech engines.

## Coverage limits at the time of the review

The release workflow builds the native Cargo application and the current-user NSIS installer but does not run `cargo test`. The
manual checks do not replace automated regression coverage for recording state,
clipboard restoration, file transcription cancellation, history persistence,
audio decoding/resampling, model download integrity, or model-server recovery.
Long transcript splitting has one sentence-boundary test; it has no explicit
coverage for long unbroken Unicode input. This cleanup adds no tests or tooling
for those existing gaps.

## Verification of this cleanup

- All four Rust tests passed, and `cargo build --manifest-path
  desktop/Cargo.toml --locked` succeeded.
- Shell and PowerShell syntax checks passed. The generator's ten clip names
  match the ten remaining WAV files.
- The current debug build processed all ten audio clips and eight typed inputs
  with DirectML speech recognition and Vulkan cleanup. All 18 returned output
  with cleanup enabled. Results are in the ignored `tests/last_pruned.json`.
- Output review found garbled Spanish audio results. The fixture generator uses
  the English Microsoft Zira voice for every clip, including Spanish. The typed
  Spanish cases produced Spanish text. Keep these audio cases visible as a
  fixture/recognition quality concern; successful execution does not establish
  their correctness. The money case also kept "thirty dollars" in words instead
  of applying the documented number-formatting rule.
- The interactive Notepad and hotkey checks were reviewed but not run.
