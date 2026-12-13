(() => {
  const $ = (s, c = document) => c.querySelector(s);
  const $$ = (s, c = document) => Array.from(c.querySelectorAll(s));
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const reduceQuery = matchMedia("(prefers-reduced-motion: reduce)");
  const reduce = () => reduceQuery.matches;

  /* Menu */
  const menuBtn = $(".menu-btn");
  const links = $("#nav-links");
  const closeMenu = () => { links.classList.remove("open"); menuBtn.setAttribute("aria-expanded", "false"); };
  menuBtn.addEventListener("click", () => {
    const open = links.classList.toggle("open");
    menuBtn.setAttribute("aria-expanded", String(open));
  });
  links.addEventListener("click", (e) => { if (e.target.closest("a")) closeMenu(); });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && links.classList.contains("open")) {
      closeMenu();
      menuBtn.focus();
    }
  });
  document.addEventListener("click", (e) => {
    if (!e.target.closest(".nav")) closeMenu();
  });

  /* Overlay pill, rebuilt from the app's overlay */
  const tpl = $("#pill-tpl");
  const pills = [];
  const BARS = 14;

  function initPill(el) {
    el.appendChild(tpl.content.cloneNode(true));
    const barsBox = $(".bars", el);
    const bars = Array.from({ length: BARS }, () => barsBox.appendChild(document.createElement("span")));
    const p = { el, bars, time: $(".time", el), start: performance.now(), visible: true };
    el._pill = p;
    el.dataset.state = el.dataset.pill;
    if (el.dataset.hint) $(".hint", el).textContent = el.dataset.hint;
    if (el.dataset.label) $(".busy-label", el).textContent = el.dataset.label;
    if (el.dataset.message) $(".message", el).textContent = el.dataset.message;
    pills.push(p);
    return p;
  }

  function setPill(el, state, opts = {}) {
    const p = el._pill;
    el.dataset.state = state;
    if (state === "listening") {
      p.start = performance.now();
      $(".hint", el).textContent = opts.hint || "hold";
    }
    if (opts.label) $(".busy-label", el).textContent = opts.label;
  }

  $$("[data-pill]").forEach(initPill);

  if ("IntersectionObserver" in window) {
    const vis = new IntersectionObserver((entries) => entries.forEach((e) => { e.target._pill.visible = e.isIntersecting; }));
    pills.forEach((p) => vis.observe(p.el));
  }

  function levels(t) {
    const env = 0.55 + 0.45 * Math.sin(t / 700);
    return (i) => {
      const v = 0.5 + 0.5 * Math.sin(t / 170 + i * 0.8) * Math.sin(t / 310 - i * 0.45);
      return 0.14 + 0.86 * Math.min(1, Math.abs(v) * env * 1.4);
    };
  }

  let frameId = 0;
  function frame(now) {
    if (reduce()) { staticBars(); return; }
    const level = levels(now);
    for (const p of pills) {
      if (!p.visible || p.el.dataset.state !== "listening" || p.el.closest(".how-view:not(.on)")) continue;
      p.bars.forEach((b, i) => { b.style.transform = `scaleY(${level(i).toFixed(3)})`; });
      const s = Math.floor(Math.max(0, now - p.start) / 1000) % 60;
      const label = `0:${s < 10 ? "0" : ""}${s}`;
      if (p.time.textContent !== label) p.time.textContent = label;
    }
    frameId = requestAnimationFrame(frame);
  }

  function staticBars() {
    const level = levels(1800);
    pills.forEach((p) => p.bars.forEach((b, i) => { b.style.transform = `scaleY(${level(i).toFixed(3)})`; }));
  }

  if (reduce()) staticBars(); else frameId = requestAnimationFrame(frame);
  reduceQuery.addEventListener?.("change", () => {
    cancelAnimationFrame(frameId);
    if (reduce()) staticBars(); else frameId = requestAnimationFrame(frame);
  });

  // Show a complete example on first paint, then trace the edits in time with speech.
  const example = $(".dictation");
  const spoken = $("#spoken");
  const typed = $("#typed");
  const playback = $("#playback");
  const trace = $(".trace");
  const bars = Array.from({ length: 54 }, () => trace.appendChild(document.createElement("i")));
  const examples = [
    ["Hey Sam, [um, ]let’s meet at [two, actually ]three.", "Hey Sam, let’s meet at 3."],
    ["[Uh, ]can you send [the ]the slides by Friday?", "Can you send the slides by Friday?"],
    ["Let’s call on [Monday, no, ]Tuesday at noon.", "Let’s call on Tuesday at noon."],
  ];
  let paused = reduce();
  let visible = true;
  let elapsed = 0;
  let last = 0;
  let index = -1;
  let animation;
  const sound = $("#sound");
  const voice = new Audio();
  const clips = ["meet", "slides", "call"];
  const click = new Audio("audio/click.mp3");
  const confirmation = new Audio("audio/confirmation.mp3");
  click.volume = .18;
  confirmation.volume = .12;
  let audible = false;

  function playVoice() {
    if (!audible || paused || !visible || document.hidden || $("#how").open || voice.ended) return;
    voice.play().catch(error => {
      if (error.name !== "AbortError") setSound(false);
    });
  }

  function setSound(enabled) {
    audible = enabled;
    sound.setAttribute("aria-pressed", String(enabled));
    sound.title = enabled ? "Mute demo sound" : "Turn on demo sound";
    if (!enabled) {
      voice.pause();
      click.pause();
      confirmation.pause();
      paused = reduce();
      syncPlayback();
      return;
    }
    elapsed = index * 7500;
    paused = false;
    voice.src = "audio/" + clips[index] + ".mp3";
    syncPlayback();
  }
  sound.hidden = false;
  sound.addEventListener("click", () => setSound(!audible));
  document.addEventListener("visibilitychange", syncPlayback);
  document.addEventListener("click", e => {
    if (!audible || !e.target.closest(".modes button, .pick input, #watch, #replay, .range-names button")) return;
    click.currentTime = 0;
    click.play().catch(() => {});
  });
  voice.addEventListener("ended", () => {
    if (!audible || paused || !visible) return;
    confirmation.currentTime = 0;
    confirmation.play().catch(() => {});
  });

  function drawExample(now) {
    if (last && (!audible || voice.ended)) elapsed += Math.max(0, Math.min(now - last, 60));
    if (audible && !voice.ended) elapsed = index * 7500 + voice.currentTime * 1000;
    last = now;
    const next = Math.floor(elapsed / 7500) % examples.length;
    const phase = elapsed % 7500;
    if (index !== next) {
      index = next;
      if (audible) {
        voice.src = "audio/" + clips[index] + ".mp3";
        playVoice();
      }
      const [raw, result] = examples[index];
      spoken.innerHTML = raw.replace(/\[(.*?)\]/g, "<span>$1</span>");
      typed.textContent = result;
      if (elapsed && !reduce()) {
        spoken.animate([{ opacity: 0, transform: "translateY(4px)" }, { opacity: 1, transform: "none" }], { duration: 240 });
      }
    }
    example.classList.toggle("editing", reduce() || (audible ? voice.ended : phase > 800));
    if (audible && !reduce()) {
      const result = voice.ended ? examples[index][1] : "Listening…";
      if (typed.textContent !== result) typed.textContent = result;
    } else if (elapsed >= 7500 && !reduce()) {
      const result = examples[index][1];
      const count = Math.max(0, Math.floor((phase - 850) / 32));
      if (typed.textContent.length !== Math.min(count, result.length)) typed.textContent = result.slice(0, count);
    } else if (typed.textContent !== examples[index][1]) {
      typed.textContent = examples[index][1];
    }
    const time = reduce() ? 0 : elapsed / 1000;
    if (!reduce() || !bars[0].style.transform) bars.forEach((bar, i) => {
      const shape = Math.abs(Math.sin(i * .27 - time * 2) * Math.cos(i * .107 + time));
      const amplitude = .15 + shape * (.55 + .3 * Math.sin(i * 7 + time * 9));
      bar.style.transform = `scaleY(${amplitude.toFixed(3)})`;
    });
    if (!paused && visible && !document.hidden && !$("#how").open) animation = requestAnimationFrame(drawExample);
  }

  function syncPlayback() {
    cancelAnimationFrame(animation);
    last = 0;
    playback.hidden = reduce() && !audible;
    if (paused || !visible || document.hidden || $("#how").open) {
      voice.pause();
      confirmation.pause();
    } else playVoice();
    example.classList.toggle("paused", paused);
    playback.setAttribute("aria-label", paused ? "Play example" : "Pause example");
    drawExample(performance.now());
  }
  playback.addEventListener("click", () => { paused = !paused; syncPlayback(); });
  reduceQuery.addEventListener("change", () => { paused = reduce(); syncPlayback(); });
  if ("IntersectionObserver" in window) {
    new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      syncPlayback();
    }).observe(example);
  }
  syncPlayback();

  const shortcut = $("#shortcut-pill");
  const keys = $(".keys");
  const modes = $$(".modes button");
  let sequence = 0;

  async function showShortcut(mode) {
    const current = ++sequence;
    modes.forEach(button => button.setAttribute("aria-pressed", String(button.dataset.mode === mode)));
    function press(down, escape = false) {
      $$("kbd", keys).forEach(key => { key.hidden = (key.textContent === "Esc") !== escape; });
      keys.classList.toggle("down", down);
    }
    const tap = mode === "tap";
    press(!reduce());
    setPill(shortcut, "listening", { hint: tap ? "hands-free" : "hold" });
    if (reduce()) {
      if (mode === "cancel") { press(false, true); setPill(shortcut, "cancelled"); }
      return;
    }
    if (tap) {
      await sleep(180);
      if (current !== sequence) return;
      press(false);
    }
    await sleep(1900);
    if (current !== sequence) return;
    if (mode === "cancel") {
      press(true, true);
      setPill(shortcut, "cancelled");
      await sleep(180);
      if (current === sequence) press(false, true);
      return;
    }
    if (tap) {
      press(true);
      await sleep(180);
      if (current !== sequence) return;
    }
    press(false);
    for (const label of ["Transcribing", "Polishing"]) {
      setPill(shortcut, "busy", { label });
      await sleep(650);
      if (current !== sequence) return;
    }
    setPill(shortcut, "done");
  }
  modes.forEach(button => button.addEventListener("click", () => showShortcut(button.dataset.mode)));
  if ("IntersectionObserver" in window) {
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      observer.disconnect();
      if (!sequence) showShortcut("hold");
    }, { threshold: .5 });
    observer.observe($(".workflow-ui"));
  }

  /* Cleanup demo. Written samples only: no microphone, no network. */
  const samples = [
    { raw: "hey [x:um] can you send me [x:the] the invoice for [c:october] when you get a chance thanks", out: "Hey, can you send me the invoice for October when you get a chance? Thanks." },
    { raw: "let's meet at [x:five no wait at] six tomorrow", out: "Let's meet at six tomorrow." },
    { raw: "the file is about [c:five hundred megabytes] upload it to [c:github dot com]", out: "The file is about 500 MB. Upload it to github.com." },
    { raw: "i deployed the [c:javascript] app on [c:mac os] with [c:postgres sql]", out: "I deployed the JavaScript app on macOS with PostgreSQL." },
    { raw: "shopping list [c:first] eggs [c:second] oat milk [c:third] coffee", out: "Shopping list:\n1. Eggs\n2. Oat milk\n3. Coffee" },
    { raw: "dear sam [c:new paragraph] thanks for the update [c:new paragraph] talk soon", out: "Dear Sam,\n\nThanks for the update.\n\nTalk soon." },
    { raw: "[x:eh] bueno mañana nos vemos a las cinco y [x:eh] traigo los documentos", out: "Mañana nos vemos a las cinco y traigo los documentos." },
  ];

  const stage = $("#stage");
  const rawEl = $("#raw");
  const outEl = $("#out");
  const demoPill = $("#demo-pill");
  const replay = $("#replay");
  let runId = 0;
  let current = 0;

  function buildRaw(text) {
    rawEl.textContent = "";
    const words = [];
    text.split(/(\[[xc]:[^\]]+\])/).filter(Boolean).forEach((seg) => {
      const m = seg.match(/^\[([xc]):(.+)\]$/);
      const cls = m ? m[1] : "";
      (m ? m[2] : seg).trim().split(/\s+/).forEach((w) => {
        const span = document.createElement("span");
        span.className = "w" + (cls ? " " + cls : "");
        span.textContent = w;
        rawEl.append(span, " ");
        words.push(span);
      });
    });
    return words;
  }

  async function run(i) {
    const id = ++runId;
    const s = samples[i];
    const words = buildRaw(s.raw);
    outEl.classList.remove("fresh");
    if (reduce() || !demoPill) {
      stage.classList.add("polished");
      outEl.textContent = s.out;
      if (demoPill) setPill(demoPill, "done");
      return;
    }
    stage.classList.remove("polished");
    outEl.textContent = "";
    words.forEach((w) => { w.style.visibility = "hidden"; });
    setPill(demoPill, "listening", { hint: "hold" });
    const step = Math.min(110, 1800 / words.length);
    for (const w of words) {
      await sleep(step);
      if (id !== runId) return;
      w.style.visibility = "";
    }
    await sleep(350);
    if (id !== runId) return;
    setPill(demoPill, "busy", { label: "Transcribing" });
    await sleep(600);
    if (id !== runId) return;
    setPill(demoPill, "busy", { label: "Polishing" });
    stage.classList.add("polished");
    await sleep(900);
    if (id !== runId) return;
    setPill(demoPill, "done");
    outEl.textContent = s.out;
    void outEl.offsetWidth;
    outEl.classList.add("fresh");
  }

  if (stage) {
    replay.hidden = false;
    $$('input[name="sample"]').forEach((r) => r.addEventListener("change", () => { current = Number(r.value); run(current); }));
    replay.addEventListener("click", () => run(current));
    if ("IntersectionObserver" in window) {
      const once = new IntersectionObserver((entries) => {
        if (entries.some((e) => e.isIntersecting)) { once.disconnect(); run(current); }
      }, { threshold: 0.4 });
      once.observe(stage);
    } else {
      stage.classList.add("polished");
    }
  }

  /* First-run download simulation. Nothing is downloaded. */
  const frag = $("#dl-frag");
  if (frag) {
    const btn = $("#dl-btn");
    const list = $("#dl-list");
    const box = $("#dl-box");
    const noteText = $("#dl-note-text");
    const resetBtn = $("#dl-reset");
    const dots = { stt: $('[data-for="stt"]'), llm: $('[data-for="llm"]') };
    const label = { stt: $('[data-l="stt"]'), llm: $('[data-l="llm"]') };
    const sub = { stt: $('[data-s="stt"]'), llm: $('[data-s="llm"]') };
    const fills = [$('[data-fill="0"]'), $('[data-fill="1"]')];
    const pcts = [$('[data-pct="0"]'), $('[data-pct="1"]')];
    const state = (key, st, text, subtext) => { dots[key].dataset.state = st; label[key].textContent = text; sub[key].textContent = subtext; };

    function setMissing() {
      state("stt", "missing", "Missing", "Speech model not downloaded");
      state("llm", "missing", "Missing", "Cleanup model not downloaded");
      box.hidden = false; list.hidden = true; btn.hidden = false; btn.disabled = false;
      fills.forEach((f, i) => { f.style.transform = "scaleX(0)"; pcts[i].textContent = "0%"; });
      noteText.textContent = "Try the setup demo. It won’t download any files.";
      resetBtn.hidden = true;
    }

    function setReady() {
      state("stt", "ready", "Ready", "Cohere Transcribe 2 Nano");
      state("llm", "ready", "Ready", "Qwen3 4B Instruct");
      box.hidden = true;
      noteText.textContent = "Setup demo complete. Murmur can now work offline.";
      resetBtn.hidden = false;
    }

    function progress(i, v) {
      fills[i].style.transform = `scaleX(${v})`;
      pcts[i].textContent = `${Math.round(v * 100)}%`;
    }

    btn.hidden = false;
    setMissing();
    btn.addEventListener("click", async () => {
      btn.disabled = true;
      list.hidden = false;
      state("stt", "loading", "Downloading", "Speech model not downloaded");
      state("llm", "loading", "Downloading", "Qwen3 4B Instruct");
      if (reduce()) { progress(0, 1); progress(1, 1); await sleep(300); setReady(); return; }
      const t0 = performance.now();
      const total = 3200;
      await new Promise((resolve) => {
        const tick = (now) => {
          const t = now - t0;
          progress(0, Math.min(1, t / (total * 0.6)));
          progress(1, Math.min(1, Math.max(0, (t - total * 0.25) / (total * 0.75))));
          if (t < total) requestAnimationFrame(tick); else resolve();
        };
        requestAnimationFrame(tick);
      });
      setReady();
    });
    resetBtn.addEventListener("click", () => { setMissing(); btn.focus(); });
  }

  /* Vocabulary chips, replacements, history */
  const chips = $("#chips");
  if (chips) {
    const input = $("#chip-input");
    const xSvg = '<svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6"/></svg>';
    const has = (t) => $$(".u-chip", chips).some((c) => c.firstChild.textContent.toLowerCase() === t.toLowerCase());
    input.addEventListener("keydown", (e) => {
      if (e.key !== "Enter") return;
      e.preventDefault();
      const term = input.value.trim();
      if (!term || has(term)) { input.value = ""; return; }
      const chip = document.createElement("span");
      chip.className = "u-chip";
      chip.append(term);
      const x = document.createElement("button");
      x.type = "button";
      x.className = "u-x";
      x.setAttribute("aria-label", `Remove ${term}`);
      x.innerHTML = xSvg;
      chip.append(x);
      chips.insertBefore(chip, input);
      input.value = "";
    });
    chips.addEventListener("click", (e) => {
      const x = e.target.closest(".u-x");
      if (!x) return;
      x.closest(".u-chip").remove();
      input.focus();
    });

    $("#repl-add").addEventListener("click", () => {
      const row = document.createElement("div");
      row.className = "u-replacement";
      row.innerHTML = '<input type="text" aria-label="Replace this phrase"><span class="u-arrow" aria-hidden="true">→</span><input type="text" aria-label="With this text">';
      $("#repl").append(row);
      $("input", row).focus();
    });
  }

  $$(".u-entry").forEach((entry) => {
    const toggle = $(".u-icon", entry);
    const detail = $(".u-detail", entry);
    toggle.addEventListener("click", () => {
      const open = toggle.getAttribute("aria-expanded") === "true";
      toggle.setAttribute("aria-expanded", String(!open));
      detail.hidden = open;
    });
    const copy = $("[data-copy]", entry);
    copy.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText($(".u-et", entry).textContent);
        copy.textContent = "Copied";
        setTimeout(() => { copy.textContent = "Copy"; }, 1200);
      } catch (_) { /* clipboard blocked: leave the button as it is */ }
    });
  });

  /* How it works */
  const range = $("#how-range");
  if (range) {
    const views = $$(".how-view");
    const names = $$("#range-names button");
    const clause = $("#how-clause");
    const line = $("#how-line");

    const stages = [
      { name: "Listen", clause: "Murmur listens.", line: "Hold the shortcut and talk, or tap it for hands-free." },
      { name: "Write", clause: "It transcribes your voice.", line: "Speech recognition runs on your computer." },
      { name: "Clean up", clause: "It cleans up the text.", line: "The language model runs on your computer too." },
      { name: "Paste", clause: "It pastes into your app.", line: "Murmur restores your clipboard text after it pastes." },
    ];
    function update() {
      const i = Number(range.value);

      range.setAttribute("aria-valuetext", stages[i].name);
      views.forEach((v, n) => v.classList.toggle("on", n === i));
      names.forEach((b, n) => b.setAttribute("aria-pressed", String(n === i)));
      clause.textContent = stages[i].clause;
      line.textContent = stages[i].line;
    }
    const dialog = $("#how");
    const watch = $("#watch");
    let advance;
    function stopDemo() {
      clearInterval(advance);
    }
    watch.hidden = false;
    watch.addEventListener("click", () => {
      range.value = 0;
      update();
      dialog.showModal();
      syncPlayback();
      setPill($(".how-view .pill"), "listening");
      if (reduce()) return;
      advance = setInterval(() => {
        range.stepUp();
        update();
        if (range.value === range.max) stopDemo();
      }, 3000);
    });
    $(".dismiss").addEventListener("click", () => dialog.close());
    dialog.addEventListener("close", stopDemo);
    dialog.addEventListener("close", syncPlayback);
    dialog.addEventListener("keydown", stopDemo);
    reduceQuery.addEventListener("change", stopDemo);
    range.addEventListener("input", () => { stopDemo(); update(); });
    names.forEach((b) => b.addEventListener("click", () => { stopDemo(); range.value = b.dataset.i; update(); }));
    update();
  }

})();
