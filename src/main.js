const { invoke } = window.__TAURI__.core;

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
const canvas = document.getElementById("sphereCanvas");
const ctx = canvas ? canvas.getContext("2d") : null;

function setStatus(text, ok = true) {
  if (!statusBadge) return;
  statusBadge.textContent = text;
  statusBadge.style.color = ok ? "#22c55e" : "#ef4444";
}

function addMessage(role, text) {
  if (!chatEl) return;
  const div = document.createElement("div");
  div.className = "msg " + role;
  div.textContent = text;
  chatEl.appendChild(div);
  chatEl.scrollTop = chatEl.scrollHeight;
}

async function sendMessage() {
  const text = (inputEl?.value || "").trim();
  if (!text || isProcessing) return;
  isProcessing = true;
  setStatus("Pensando...");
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
      const u = new SpeechSynthesisUtterance(String(reply));
      u.lang = "es-ES";
      speechSynthesis.speak(u);
    }
    setStatus("Listo");
  } catch (e) {
    addMessage("system", "Error: " + (e?.message || e));
    setStatus("Error", false);
  } finally {
    isProcessing = false;
  }
}

function setupMic() {
  if (!("webkitSpeechRecognition" in window || "SpeechRecognition" in window)) {
    if (micBtn) micBtn.disabled = true;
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
    sendMessage();
  };
  recognition.onerror = () => {
    isListening = false;
    micBtn?.classList.remove("active");
    if (voiceState) voiceState.textContent = "OFF";
  };
  recognition.onend = () => {
    isListening = false;
    micBtn?.classList.remove("active");
    stopVolume();
    if (voiceState) voiceState.textContent = voiceEnabled ? "ON" : "OFF";
  };
}

async function startVolume() {
  try {
    micStream = await navigator.mediaDevices.getUserMedia({ audio: true });
    audioContext = new (window.AudioContext || window.webkitAudioContext)();
    const src = audioContext.createMediaStreamSource(micStream);
    analyser = audioContext.createAnalyser();
    analyser.fftSize = 256;
    src.connect(analyser);
    const data = new Uint8Array(analyser.frequencyBinCount);
    const tick = () => {
      analyser.getByteFrequencyData(data);
      let sum = 0;
      for (let i = 0; i < data.length; i++) sum += data[i];
      volumeLevel = sum / data.length / 255;
      animFrameVol = requestAnimationFrame(tick);
    };
    tick();
  } catch (_) {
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
  volumeLevel = 0;
}

function toggleMic() {
  if (!recognition) return;
  if (isListening) {
    try { recognition.stop(); } catch (_) {}
    isListening = false;
    micBtn?.classList.remove("active");
    stopVolume();
  } else {
    try {
      recognition.start();
      isListening = true;
      micBtn?.classList.add("active");
      startVolume();
      if (voiceState) voiceState.textContent = "MIC";
    } catch (e) {
      addMessage("system", "No se pudo iniciar el microfono: " + e);
    }
  }
}

const particles = [];
const N = 180;
for (let i = 0; i < N; i++) {
  const theta = Math.random() * Math.PI * 2;
  const phi = Math.acos(2 * Math.random() - 1);
  particles.push({ theta, phi, r: 0.85 + Math.random() * 0.15, speed: 0.002 + Math.random() * 0.004 });
}

function resizeCanvas() {
  if (!canvas || !canvas.parentElement) return;
  const size = Math.min(canvas.parentElement.clientWidth, canvas.parentElement.clientHeight, 420);
  canvas.width = size;
  canvas.height = size;
}

function drawSphere() {
  if (!ctx || !canvas) return;
  const w = canvas.width, h = canvas.height;
  const cx = w / 2, cy = h / 2;
  const baseR = Math.min(w, h) * 0.38 * (1 + volumeLevel * 0.35);
  ctx.clearRect(0, 0, w, h);
  const g = ctx.createRadialGradient(cx, cy, baseR * 0.2, cx, cy, baseR * 1.4);
  g.addColorStop(0, "rgba(59,130,246,0.25)");
  g.addColorStop(1, "rgba(11,16,32,0)");
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(cx, cy, baseR * 1.4, 0, Math.PI * 2);
  ctx.fill();
  for (const p of particles) {
    p.theta += p.speed * (1 + volumeLevel * 3);
    const x = cx + baseR * p.r * Math.sin(p.phi) * Math.cos(p.theta);
    const y = cy + baseR * p.r * Math.cos(p.phi);
    const z = Math.sin(p.phi) * Math.sin(p.theta);
    const alpha = 0.35 + 0.55 * ((z + 1) / 2);
    const size = 1.5 + ((z + 1) / 2) * 2.2 + volumeLevel * 2;
    ctx.beginPath();
    ctx.fillStyle = `rgba(34,211,238,${alpha})`;
    ctx.arc(x, y, size, 0, Math.PI * 2);
    ctx.fill();
  }
  requestAnimationFrame(drawSphere);
}

async function openSettings() {
  try {
    const s = await invoke("get_settings");
    if (apiKeyInput) apiKeyInput.value = s.api_key || "";
    if (baseUrlInput) baseUrlInput.value = s.base_url || "https://integrate.api.nvidia.com/v1";
    if (modelInput) modelInput.value = s.model || "nvidia/nemotron-3.5-super-vl-120b-a12b";
  } catch (_) {}
  settingsModal?.classList.remove("hidden");
}

async function saveSettings() {
  try {
    await invoke("save_api_settings", {
      apiKey: apiKeyInput?.value || "",
      baseUrl: baseUrlInput?.value || "",
      model: modelInput?.value || "",
    });
    addMessage("system", "Ajustes guardados.");
    settingsModal?.classList.add("hidden");
  } catch (e) {
    addMessage("system", "No se pudieron guardar ajustes: " + e);
  }
}

function wireUi() {
  sendBtn?.addEventListener("click", sendMessage);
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
  closeSettingsBtn?.addEventListener("click", () => settingsModal?.classList.add("hidden"));
}

window.addEventListener("resize", resizeCanvas);
window.addEventListener("DOMContentLoaded", () => {
  wireUi();
  setupMic();
  resizeCanvas();
  drawSphere();
  setStatus("Listo");
  addMessage("system", "Asistente listo. Configura tu API key en Ajustes si hace falta.");
});
