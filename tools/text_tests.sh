#!/bin/sh
# Runs typed transcripts (no audio) through the cleanup LLM. Useful for prompt work.
cd "$(dirname "$0")/.."
./src-tauri/target/release/murmur.exe --test \
  "Eh, ¿cuál es la capital de España?" \
  "Um, necesito hacer un deploy a production hoy, um, después del standup, o sea, antes de las tres." \
  "Uh, write a Python function that that reverses a string." \
  "Hmm, how do I, you know, install Docker on Ubuntu?" \
  "So, um, the the price is like twenty five dollars, no, thirty dollars, for the first of March." \
  "Send an email to maria dot lopez at company dot io about the five percent increase." \
  "I need three things: first, milk. Second, eggs. Third, bread." \
  "Okay, new paragraph. Thanks for your help." \
  --out tests/last_text.json > /dev/null || echo "murmur --test failed"
node -e '
const r = require("./tests/last_text.json");
for (const c of r.clips) console.log("RAW:     " + c.file + "\nCLEANED: " + c.result.cleaned.replace(/\n/g, "\n") + "  [" + c.result.llm_ms + " ms]\n");'
