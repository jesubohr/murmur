# Test review

The December 2026 review reduced the manual model corpus from 24 cases to 18
(12 to 10 audio clips and 12 to 8 typed transcripts). It kept all four Rust
tests. Production code, the CLI test modes, and the UI preview mock did not need
changes for this cleanup.

## Automated tests

Run `cargo test --manifest-path src-tauri/Cargo.toml --locked` from the project
root. The four tests in `src-tauri/src/pipeline.rs` protect core transcript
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
results for human review. They have no expected-output assertions and do not
establish a passing quality score. Their error handlers can also mask a failed
CLI invocation, so check the process outcome and use fresh output when reviewing
results.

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
- `ui/mock.js` supports browser previews; it is not an automated test suite.

## Existing coverage limits

The release workflow builds the installer but does not run `cargo test`. The
manual checks do not replace automated regression coverage for recording state,
clipboard restoration, file transcription cancellation, history persistence,
audio decoding/resampling, model download integrity, or model-server recovery.
Long transcript splitting has one sentence-boundary test; it has no explicit
coverage for long unbroken Unicode input. This cleanup adds no tests or tooling
for those existing gaps.

## Verification of this cleanup

- All four Rust tests passed, and `cargo build --manifest-path
  src-tauri/Cargo.toml --locked` succeeded.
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
