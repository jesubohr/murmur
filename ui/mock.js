// Browser-only stand-in for the Tauri backend. Does nothing inside the real app.
// Options (query string): ?status=missing|loading|error  ?state=listening&mode=toggle (overlay)
(() => {
  if (window.__TAURI__) return;

  const params = new URLSearchParams(location.search);
  const handlers = {};
  const emit = (name, payload) => (handlers[name] || []).forEach((fn) => fn({ payload }));
  const ago = (minutes) => new Date(Date.now() - minutes * 60000).toISOString();

  let settings = {
    hotkey: "Ctrl+Shift+Space",
    inputDevice: null,
    sttDevice: "gpu",
    speechModel: "parakeet",
    cleanupEnabled: true,
    cleanupModel: "eloq",
    vocabulary: ["Murmur", "Tauri", "Parakeet", "Acme"],
    replacements: [
      { from: "ack me", to: "Acme" },
      { from: "my address", to: "221B Baker Street" },
    ],
    pasteMode: "paste",
    sounds: true,
    launchAtLogin: false,
  };

  const mockModels = ["eloq"];
  const speechModels = [
    ["parakeet", "Parakeet v3", 670_000_000, "25 languages"],
    ["cohere-transcribe-2.0", "Cohere Transcribe 2", 2352361856, "14 languages"],
    ["cohere-transcribe-2.0-nano", "Cohere Transcribe 2 Nano", 527797280, "14 languages"],
    ["whisper-large-v3-turbo", "Whisper Turbo", 886381728, "Multilingual"],
    ["whisper-tiny", "Whisper Tiny", 45981088, "Multilingual"],
    ["whisper-base", "Whisper Base", 84962880, "Multilingual"],
    ["whisper-small", "Whisper Small", 269751136, "Multilingual"],
    ["whisper-medium", "Whisper Medium", 831538144, "Multilingual"],
    ["whisper-large-v3", "Whisper Large v3", 1668741440, "Multilingual"],
    ["qwen3-asr-0.6b", "Qwen3 ASR 0.6B", 850423456, "Multilingual"],
    ["qwen3-asr-1.7b", "Qwen3 ASR 1.7B", 2185030624, "Multilingual"],
    ["canary-180m-flash", "Canary 180M Flash", 218447648, "English"],
    ["moonshine-base", "Moonshine Base", 77476480, "English"],
  ].map(([id, name, size, description]) => ({ id, name, size, description, installed: id === "parakeet" }));
  const ready = { state: "ready" };
  const statusVariants = {
    missing: { stt: { state: "missing", message: "Speech model not downloaded" }, llm: ready, modelsMissing: true },
    loading: { stt: ready, llm: { state: "loading" }, modelsMissing: false },
    error: { stt: ready, llm: { state: "error", message: "Eloq could not start. Restart Murmur." }, modelsMissing: false },
  };
  let status = {
    stt: ready,
    llm: ready,
    sttDeviceActive: "DirectML · AMD Radeon RX 6600",
    llmDevice: "CPU",
    modelsMissing: false,
    version: "0.1.0",
    ...statusVariants[params.get("status")],
  };

  let history = [
    {
      id: "6", timestamp: ago(0.5),
      raw: "Mm, lets do this first and then I don't now, put these things here to to mhm be able to have good",
      cleaned: "Let's do this first, then put these things here so we can have this set up.",
      sttMs: 412, llmMs: 880, totalMs: 1342, cleanupUsed: true,
    },
    {
      id: "5", timestamp: ago(12),
      raw: "hey can you send me the invoice for october when you get a chance thanks",
      cleaned: "Hey, can you send me the invoice for October when you get a chance? Thanks.",
      sttMs: 380, llmMs: 760, totalMs: 1190, cleanupUsed: true,
    },
    {
      id: "4", timestamp: ago(65),
      raw: "git checkout dash b feature slash overlay",
      cleaned: "git checkout -b feature/overlay",
      sttMs: 340, llmMs: 0, totalMs: 352, cleanupUsed: false,
    },
    {
      id: "3", timestamp: ago(60 * 5),
      raw: "um so the meeting is moved to thursday at three p m and uh please bring the ack me report",
      cleaned: "The meeting is moved to Thursday at 3 PM. Please bring the Acme report.",
      sttMs: 455, llmMs: 1010, totalMs: 1510, cleanupUsed: true,
    },
    {
      id: "2", timestamp: ago(60 * 30),
      raw: "remember to water the plants before leaving",
      cleaned: "Remember to water the plants before leaving.",
      sttMs: 300, llmMs: 540, totalMs: 868, cleanupUsed: true,
    },
  ];

  const devices = ["Microphone Array (Realtek Audio)", "Headset Microphone (Jabra Evolve2 65)", "Line In (USB Audio Interface)"];

  function simulateDownload() {
    const files = [
      { file: "parakeet-tdt-v3.onnx", total: 670e6 },
    ];
    let tick = 0;
    const timer = setInterval(() => {
      tick += 1;
      files.forEach((f, i) => {
        const downloaded = Math.min(f.total, f.total * Math.max(0, (tick - i * 4) / 20));
        emit("download-progress", { file: f.file, downloaded, total: f.total, done: downloaded >= f.total });
      });
      if (tick >= 20) {
        clearInterval(timer);
        status = { ...status, stt: ready, llm: ready, modelsMissing: false };
        emit("status-changed", status);
      }
    }, 250);
  }

  let cancelRequested = false;

  function simulateTranscription(cleanup) {
    const stages = cleanup ? ["transcribing", "polishing"] : ["transcribing"];
    const ticksPerStage = 10;
    cancelRequested = false;
    return new Promise((resolve, reject) => {
      let tick = 0;
      const timer = setInterval(() => {
        const stage = stages[Math.floor(tick / ticksPerStage)];
        tick += 1;
        emit("file-progress", { stage, progress: ((tick - 1) % ticksPerStage + 1) / ticksPerStage });
        if (cancelRequested) {
          clearInterval(timer);
          return reject("Cancelled");
        }
        if (tick < stages.length * ticksPerStage) return;
        clearInterval(timer);
        const raw = "so um this is the interview recording where we talk about the the launch plan";
        const entry = {
          id: String(Date.now()), timestamp: new Date().toISOString(),
          raw,
          cleaned: cleanup ? "This is the interview recording where we talk about the launch plan." : raw,
          sttMs: 1000, llmMs: cleanup ? 1000 : 0, totalMs: tick * 100, cleanupUsed: cleanup,
        };
        history.unshift(entry);
        emit("history-added", entry);
        resolve(entry);
      }, 100);
    });
  }

  const commands = {
    get_settings: () => settings,
    save_settings: ({ settings: next }) => {
      if (next.hotkey === "Ctrl+Alt+Delete") throw "Ctrl+Alt+Delete is reserved by Windows";
      settings = next;
      setTimeout(() => emit("settings-changed", settings), 20);
      return settings;
    },
    get_status: () => status,
    list_input_devices: () => devices,
    get_history: ({ limit }) => history.slice(0, limit),
    clear_history: () => { history = []; },
    delete_history: ({ id }) => { history = history.filter((e) => e.id !== id); },
    set_hotkey_capture: () => {},
    get_speech_models: () => speechModels,
    download_speech_model: ({ model }) => new Promise((resolve, reject) => {
      const item = speechModels.find((entry) => entry.id === model);
      if (!item) return reject("Unknown speech model");
      let tick = 0;
      const timer = setInterval(() => {
        tick += 1;
        emit("speech-progress", { model, file: "model.onnx", downloaded: item.size * tick / 10, total: item.size });
        if (tick < 10) return;
        clearInterval(timer);
        item.installed = true;
        if (settings.speechModel === model) {
          status = { ...status, stt: ready, modelsMissing: false };
          emit("status-changed", status);
        }
        resolve();
      }, 100);
    }),
    installed_cleanup_models: () => mockModels,
    download_cleanup_model: ({ model }) => mockModels.push(model),
    download_models: () => simulateDownload(),
    open_log_folder: () => {},
    save_text_file: ({ name }) => name,
    pick_audio_file: () => "C:\\Users\\me\\Music\\interview.mp3",
    transcribe_file: ({ cleanup }) => simulateTranscription(cleanup),
    cancel_transcription: () => { cancelRequested = true; },
  };

  window.__TAURI__ = {
    core: {
      invoke: (name, args) =>
        new Promise((resolve, reject) =>
          setTimeout(() => {
            try { resolve(commands[name](args)); } catch (error) { reject(error); }
          }, 60)),
    },
    event: {
      listen: (name, fn) => {
        (handlers[name] ||= []).push(fn);
        return Promise.resolve(() => { handlers[name] = handlers[name].filter((h) => h !== fn); });
      },
    },
    window: { getCurrentWindow: () => ({}) },
  };

  // Overlay: send fake mic levels while listening and cycle through the states
  if (!location.pathname.endsWith("overlay.html")) return;

  setInterval(() => {
    const syllable = Math.max(0, Math.sin(performance.now() / 180));
    emit("mic-level", Math.min(1, 0.04 + 0.5 * syllable * (0.3 + 0.7 * Math.random())));
  }, 50);

  const fixed = params.get("state");
  const mode = params.get("mode") || "hold";
  if (fixed) {
    setTimeout(() => emit("pipeline-state", { state: fixed, mode, message: "No speech detected. Check that the right microphone is selected." }), 150);
    return;
  }

  const script = [
    ["idle", 1200], ["listening", 4000, "hold"], ["transcribing", 1500], ["polishing", 1500], ["done", 1200],
    ["idle", 1000], ["listening", 3000, "toggle"], ["cancelled", 1200],
    ["idle", 1000], ["listening", 1500, "hold"], ["error", 2400, null, "No speech detected. Check that the right microphone is selected."],
  ];
  let step = 0;
  function next() {
    const [state, ms, stepMode, message] = script[step++ % script.length];
    emit("pipeline-state", { state, mode: stepMode || undefined, message });
    setTimeout(next, ms);
  }
  setTimeout(next, 200);
})();
