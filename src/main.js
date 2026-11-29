const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let history = [];
let isProcessing = false;
let voiceEnabled = false;
let recognition = null;
let isListening = false;
let audioContext = null;
let analyser = null;
let micStream = null;
let volumeLevel = 0;
let animFrameVol = null;
/** @type {string} */
let sphereState = "idle";

const chatEl = document.getElementById("chatMessages");
const inputEl = document.getElementById("userInput");
const sendBtn = document.getElementById("sendBtn");
const micBtn = document.getElementById("micBtn");
const voiceToggle = document.getElementById("voiceToggle");
const voiceState = document.getElementById("voiceState");
const statusBadge = document.getElementById("statusBadge");
const settingsBtn = document.getElementById("settingsBtn");
const settingsModal = document.getElementById("settingsModal");
const saveSettingsBtn = document.getElementById("saveSettings");
const closeSettingsBtn = document.getElementById("cancelSettings");
const apiKeyInput = document.getElementById("apiKeyInput");
const baseUrlInput = document.getElementById("baseUrlInput");
const modelInput = document.getElementById("modelInput");
const providerInput = document.getElementById("providerInput");
const canvas = document.getElementById("sphereCanvas");
const ctx = canvas ? canvas.getContext("2d") : null;

const PROVIDER_PRESETS = {
  nvidia: {
    url: "https://integrate.api.nvidia.com/v1",
    model: "nvidia/nemotron-3.5-super-vl-120b-a12b",
  },
  openai: { url: "https://api.openai.com/v1", model: "gpt-4o-mini" },
  openrouter: {
    url: "https://openrouter.ai/api/v1",
    model: "openai/gpt-4o-mini",
  },
  ollama: { url: "http://127.0.0.1:11434/v1", model: "llama3.2" },
};

function setStatus(text, ok = true) {
  if (!statusBadge) return;
  statusBadge.textContent = text;
  statusBadge.style.color = ok ? "#22c55e" : "#ef4444";
}

function setSphereState(state) {
  sphereState = state;
}

function addMessage(role, text) {
  if (!chatEl) return;
  const div = document.createElement("div");
  div.className = "msg " + role;
  div.textContent = text;
  chatEl.appendChild(div);
  chatEl.scrollTop = chatEl.scrollHeight;
}

async function sendMessage(forcedText) {
  const text = (forcedText ?? (inputEl?.value || "")).trim();
  if (!text || isProcessing) return;
  isProcessing = true;
  setStatus("Pensando...");
  setSphereState("thinking");
  addMessage("user", text);
  if (inputEl) inputEl.value = "";
  try {
    const reply = await invoke("send_message", {
      request: { message: text, history },
    });
    history.push({ role: "user", content: text });
    history.push({ role: "assistant", content: reply });
    addMessage("assistant", reply);
    if (voiceEnabled && window.speechSynthesis) {
      setSphereState("speaking");
      try {
        recognition?.stop();
      } catch (_) {}
      const u = new SpeechSynthesisUtterance(String(reply));
      u.lang = "es-ES";
      u.onend = () => {
        if (!isListening) setSphereState("idle");
      };
      speechSynthesis.speak(u);
    } else {
      setSphereState("idle");
    }
    setStatus("Listo");
  } catch (e) {
    addMessage("system", "Error: " + (e?.message || e));
    setStatus("Error", false);
    setSphereState("idle");
  } finally {
    isProcessing = false;
  }
}

async function setupAgentEvents() {
  try {
    await listen("agent-event", (event) => {
      const payload = event.payload || {};
      const kind = payload.kind;
      const content = payload.content || "";
      if (kind === "status") {
        const map = {
          thinking: ["Pensando...", "thinking"],
          planning: ["Planificando...", "planning"],
          executing: ["Ejecutando...", "executing"],
          verifying: ["Verificando...", "verifying"],
          idle: ["Listo", "idle"],
        };
        const m = map[content];
        if (m) {
          setStatus(m[0]);
          if (!(content === "idle" && isListening)) setSphereState(m[1]);
        }
      } else if (kind === "tool") {
        setStatus("Tool: " + content);
        setSphereState("tool");
        addMessage("system", "⚙️ " + content);
      } else if (kind === "tool_result") {
        const short = String(content).slice(0, 240);
        addMessage(
          "system",
          "✓ " + short + (content.length > 240 ? "…" : "")
        );
      } else if (kind === "error") {
        setStatus("Error", false);
        addMessage("system", content);
        setSphereState("error");
      }
    });
  } catch (e) {
    console.warn("agent-event listen failed", e);
  }
}

function setupMic() {
  if (!("webkitSpeechRecognition" in window || "SpeechRecognition" in window)) {
    if (micBtn) {
      micBtn.disabled = true;
      micBtn.title = "STT no disponible en este WebView";
    }
    return;
  }
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  recognition = new SR();
  recognition.lang = "es-ES";
  recognition.continuous = false;
  recognition.interimResults = false;
  recognition.onresult = (ev) => {
    const t = ev.results[0][0].transcript;
    if (inputEl) inputEl.value = t;
    sendMessage(t);
  };
  recognition.onerror = (ev) => {
    isListening = false;
    micBtn?.classList.remove("active");
    stopVolume();
    if (!isProcessing) setSphereState("idle");
    if (ev.error && ev.error !== "aborted" && ev.error !== "no-speech") {
      addMessage("system", "Micrófono: " + ev.error);
    }
  };
  recognition.onend = () => {
    isListening = false;
    micBtn?.classList.remove("active");
    stopVolume();
    if (!isProcessing) setSphereState("idle");
  };
}

async function startVolume() {
  try {
    micStream = await navigator.mediaDevices.getUserMedia({ audio: true });
    audioContext = new (window.AudioContext || window.webkitAudioContext)();
    if (audioContext.state === "suspended") await audioContext.resume();
    const src = audioContext.createMediaStreamSource(micStream);
    analyser = audioContext.createAnalyser();
    analyser.fftSize = 256;
    analyser.smoothingTimeConstant = 0.7;
    src.connect(analyser);
    const data = new Uint8Array(analyser.frequencyBinCount);
    const tick = () => {
      if (!analyser) return;
      analyser.getByteFrequencyData(data);
      let sum = 0;
      for (let i = 0; i < data.length; i++) sum += data[i];
      const raw = sum / data.length / 255;
      volumeLevel = volumeLevel * 0.6 + raw * 0.4;
      animFrameVol = requestAnimationFrame(tick);
    };
    tick();
  } catch (e) {
    volumeLevel = 0;
  }
}

function stopVolume() {
  if (animFrameVol) cancelAnimationFrame(animFrameVol);
  animFrameVol = null;
  if (micStream) {
    micStream.getTracks().forEach((t) => t.stop());
    micStream = null;
  }
  if (audioContext) {
    audioContext.close().catch(() => {});
    audioContext = null;
  }
  analyser = null;
  volumeLevel = 0;
}

function toggleMic() {
  if (!recognition) {
    addMessage(
      "system",
      "STT (Web Speech) no está disponible aquí. Usa el chat de texto — Neox G controla el PC igual."
    );
    return;
  }
  if (isListening) {
    try {
      recognition.stop();
    } catch (_) {}
    isListening = false;
    micBtn?.classList.remove("active");
    stopVolume();
    if (!isProcessing) setSphereState("idle");
  } else {
    try {
      recognition.start();
      isListening = true;
      micBtn?.classList.add("active");
      setSphereState("listening");
      setStatus("Escuchando...");
      startVolume();
    } catch (e) {
      addMessage("system", "Micrófono: " + e);
    }
  }
}

const particles = [];
for (let i = 0; i < 220; i++) {
  particles.push({
    theta: Math.random() * Math.PI * 2,
    phi: Math.acos(2 * Math.random() - 1),
    r: 0.82 + Math.random() * 0.18,
    speed: 0.002 + Math.random() * 0.005,
  });
}

function resizeCanvas() {
  if (!canvas || !canvas.parentElement) return;
  const size = Math.min(
    canvas.parentElement.clientWidth,
    canvas.parentElement.clientHeight,
    420
  );
  canvas.width = size;
  canvas.height = size;
}

function stateBoost() {
  switch (sphereState) {
    case "thinking":
      return 0.35;
    case "planning":
      return 0.4;
    case "listening":
      return 0.25 + volumeLevel * 1.4;
    case "speaking":
      return 0.45;
    case "tool":
    case "executing":
      return 0.55;
    case "verifying":
      return 0.5;
    case "error":
      return 0.3;
    default:
      return 0.08;
  }
}

function stateColor() {
  switch (sphereState) {
    case "thinking":
      return [96, 165, 250];
    case "planning":
      return [125, 211, 252];
    case "listening":
      return [34, 211, 238];
    case "speaking":
      return [167, 139, 250];
    case "tool":
    case "executing":
      return [52, 211, 153];
    case "verifying":
      return [250, 204, 21];
    case "error":
      return [248, 113, 113];
    default:
      return [56, 189, 248];
  }
}

function drawSphere() {
  if (!ctx || !canvas) return;
  const w = canvas.width,
    h = canvas.height,
    cx = w / 2,
    cy = h / 2;
  const boost = stateBoost();
  const baseR = Math.min(w, h) * 0.38 * (1 + boost * 0.35);
  const [cr, cg, cb] = stateColor();
  ctx.clearRect(0, 0, w, h);
  const g = ctx.createRadialGradient(cx, cy, baseR * 0.15, cx, cy, baseR * 1.45);
  g.addColorStop(0, `rgba(${cr},${cg},${cb},0.28)`);
  g.addColorStop(1, "rgba(11,16,32,0)");
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(cx, cy, baseR * 1.4, 0, Math.PI * 2);
  ctx.fill();
  for (const p of particles) {
    p.theta += p.speed * (1 + boost * 4 + volumeLevel * 2);
    const x = cx + baseR * p.r * Math.sin(p.phi) * Math.cos(p.theta);
    const y = cy + baseR * p.r * Math.cos(p.phi);
    const z = Math.sin(p.phi) * Math.sin(p.theta);
    const alpha = 0.3 + 0.6 * ((z + 1) / 2);
    const size = 1.4 + ((z + 1) / 2) * 2.4 + boost * 2.5 + volumeLevel * 3;
    ctx.beginPath();
    ctx.fillStyle = `rgba(${cr},${cg},${cb},${alpha})`;
    ctx.arc(x, y, size, 0, Math.PI * 2);
    ctx.fill();
  }
  requestAnimationFrame(drawSphere);
}

async function openSettings() {
  try {
    const s = await invoke("get_settings");
    if (apiKeyInput) apiKeyInput.value = s.openai_api_key || "";
    if (baseUrlInput)
      baseUrlInput.value =
        s.openai_base_url || "https://integrate.api.nvidia.com/v1";
    if (modelInput)
      modelInput.value =
        s.openai_model || "nvidia/nemotron-3.5-super-vl-120b-a12b";
    if (providerInput) providerInput.value = s.provider || "nvidia";
  } catch (_) {}
  settingsModal?.classList.remove("hidden");
}

async function saveSettings() {
  try {
    await invoke("save_api_settings", {
      settings: {
        provider: providerInput?.value || "nvidia",
        openai_api_key: apiKeyInput?.value || null,
        openai_base_url: baseUrlInput?.value || null,
        openai_model: modelInput?.value || null,
      },
    });
    addMessage("system", "Ajustes de Neox G guardados.");
    settingsModal?.classList.add("hidden");
  } catch (e) {
    addMessage("system", "No se pudieron guardar ajustes: " + e);
  }
}

function wireUi() {
  sendBtn?.addEventListener("click", () => sendMessage());
  inputEl?.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      sendMessage();
    }
  });
  micBtn?.addEventListener("click", toggleMic);
  voiceToggle?.addEventListener("change", (e) => {
    voiceEnabled = !!e.target.checked;
    if (voiceState) voiceState.textContent = voiceEnabled ? "ON" : "OFF";
  });
  settingsBtn?.addEventListener("click", openSettings);
  saveSettingsBtn?.addEventListener("click", saveSettings);
  closeSettingsBtn?.addEventListener("click", () =>
    settingsModal?.classList.add("hidden")
  );
  providerInput?.addEventListener("change", () => {
    const p = PROVIDER_PRESETS[providerInput.value];
    if (p) {
      if (baseUrlInput) baseUrlInput.value = p.url;
      if (modelInput) modelInput.value = p.model;
    }
  });
}

window.addEventListener("resize", resizeCanvas);
window.addEventListener("DOMContentLoaded", async () => {
  wireUi();
  setupMic();
  await setupAgentEvents();
  resizeCanvas();
  drawSphere();
  setStatus("Listo");
  addMessage(
    "system",
    "Neox G listo. Agente con tools reales, verificación y memoria local. Configura proveedor + API key en ⚙."
  );
});
