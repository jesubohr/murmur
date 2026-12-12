# Verification

- Reproduce the bug before editing when possible. Add a regression test for the behavior.
- Run `pnpm test` during development. Use [the test guide](tests/README.md) to select additional checks for the code you change.
- Run `pnpm run test:e2e` for desktop flow changes. Inspect the run's logs and overlay images. Keep the installed app, clipboard, and personal history intact.
- Run `pnpm run test:models` for recognition or cleanup changes. Review the raw and cleaned text, including cases that need human review.
- For performance work, compare the same inputs and device before and after the change. Run one model workload at a time.
- Fix regressions and rerun the affected checks. Report what passed, what failed, and what you could not verify.
