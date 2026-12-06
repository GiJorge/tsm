<script setup>
import { ref, computed, onMounted, onUnmounted } from "vue";
import Navbar from "./components/Navbar.vue";
import ServicesTab from "./components/ServicesTab.vue";
import EcosystemTab from "./components/EcosystemTab.vue";
import LogsTab from "./components/LogsTab.vue";
import TweaksTab from "./components/TweaksTab.vue";
import ScriptTab from "./components/ScriptTab.vue";
import ToastContainer from "./components/ToastContainer.vue";

const tailscaleUp = ref(false);
const toasts = ref([]);
let toastId = 0;
const activeTab = ref("processes");
const processes = ref([]);
const logs = ref([]);
const signalInput = ref("");
const tweakStatus = ref("");
const saveStatus = ref("");
const ecosystemStatus = ref("");
const loading = ref(false);
const applyingEcosystem = ref(false);
const wsConnected = ref(false);

const cpuLoad = ref("14.2%");
const ramUsage = ref("1.8 / 6.0 GB");
const rootStatus = ref("UID 0 (su)");
const phantomKillerDisabled = ref(false);
const selinuxMode = ref("Enforcing");
const wakeLockActive = ref(true);

const servicePorts = ref({});

const isDarkMode = ref(localStorage.getItem("tsm_theme") !== "light");
const viewMode = ref(localStorage.getItem("tsm_view_mode") || "grid");

const selectedServiceLog = ref("");
const serviceLogFiles = ref([]);
const selectedLogFile = ref("");

const logViewMode = ref("live"); // "live" | "service"
const serviceLogs = ref([]);

const wismedTemplate = `module.exports = {
  apps: [
    {
      name: "wismed",
      script: "./wismed",
      cwd: "/data/data/com.termux/files/home/wismed",
      interpreter: "none",
      autorestart: true,
      restart_delay: 5000,
      env: {
        TZ: "Etc/GMT-3",
        USER_CREATION: "true"
      }
    }
  ]
};
`;

const ecosystemPath = ref("/data/data/com.termux/files/home/ecosystem.config.js");
const ecosystemContent = ref(wismedTemplate);
const ecosystemFiles = ref([]);

const bootScriptContent = ref(`#!/system/bin/sh
until [ "$(getprop sys.boot_completed)" = "1" ]; do
    sleep 3
done

settings put global settings_enable_monitor_phantom_procs false

export TERMUX_PREFIX="/data/data/com.termux/files/usr"
export TERMUX_HOME="/data/data/com.termux/files/home"
export HOME="$TERMUX_HOME"
export PREFIX="$TERMUX_PREFIX"
export LD_LIBRARY_PATH="$TERMUX_PREFIX/lib"
export PATH="$TERMUX_PREFIX/bin:/system/bin:/system/xbin"

echo "termux_daemon_lock" > /sys/power/wake_lock

/data/data/com.termux/files/usr/bin/node \\
  /data/data/com.termux/files/usr/lib/node_modules/pm2/bin/pm2 resurrect

"$TERMUX_HOME/termux-service-manager" > "$TERMUX_HOME/termux_manager.log" 2>&1 &
`);

let socket = null;
let pollTimer = null;
const apiBase = window.location.origin;

function getWsUrl() {
  const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
  return `${protocol}//${window.location.host}/api/logs/ws`;
}

function appendLog(line) {
  logs.value.push(line.endsWith("\n") ? line : `${line}\n`);
  if (logs.value.length > 500) logs.value.shift();
}

function applyPortsToProcesses() {
  processes.value = processes.value.map((p) => ({
    ...p,
    port: servicePorts.value[p.name] ?? null,
  }));
}

async function fetchSystemTelemetry() {
  try {
    const res = await fetch(`${apiBase}/api/system`);
    if (!res.ok) return;
    const data = await res.json();
    if (typeof data.cpu_load === "string") cpuLoad.value = data.cpu_load;
    if (typeof data.ram_usage === "string") ramUsage.value = data.ram_usage;
    if (typeof data.is_root === "boolean") {
      rootStatus.value = data.is_root ? "UID 0 (su)" : "Termux User";
    }
    if (typeof data.tailscale_up === "boolean") {
      tailscaleUp.value = data.tailscale_up;
    }
  } catch (_) {}
}

function normalizeProcess(item, index) {
  const env = item.pm2_env || {};
  const monit = item.monit || {};
  const rawStatus = env.status || item.status || "stopped";
  const procName = item.name || `proc-${index}`;
  const status =
    rawStatus === "online"
      ? "Running"
      : rawStatus === "errored"
        ? "Errored"
        : rawStatus.charAt(0).toUpperCase() + rawStatus.slice(1);

  const memBytes = typeof monit.memory === "number" ? monit.memory : 0;
  const memMb = memBytes > 0 ? `${(memBytes / (1024 * 1024)).toFixed(1)} MB` : item.memory || "0 MB";
  const cpuVal = typeof monit.cpu === "number" ? `${monit.cpu}%` : item.cpu || "0%";

  return {
    id: item.pm_id ?? item.id ?? index,
    pm_id: item.pm_id ?? index,
    name: procName,
    port: servicePorts.value[procName] ?? null,
    icon: item.icon ?? env.icon ?? null,
    type: item.type || "PM2",
    status,
    pid: item.pid ?? env.axm_pid ?? null,
    cpu: cpuVal,
    memory: memMb,
    uptime: item.uptime || (env.pm_uptime ? "Active" : "0s"),
    restarts: env.restart_time ?? item.restarts ?? 0,
  };
}

async function fetchEcosystemPorts() {
  try {
    const res = await fetch(`${apiBase}/api/ecosystem/ports`);
    if (!res.ok) return;
    const data = await res.json();
    if (data && typeof data === "object") {
      servicePorts.value = data;
      applyPortsToProcesses();
    }
  } catch (_) {}
}

function addToast(title, message, type = "info", duration = 4000) {
  const id = ++toastId;
  toasts.value.push({ id, title, message, type });
  if (duration > 0) {
    setTimeout(() => {
      removeToast(id);
    }, duration);
  }
}

function removeToast(id) {
  toasts.value = toasts.value.filter((t) => t.id !== id);
}

async function fetchProcesses() {
  loading.value = true;
  try {
    const res = await fetch(`${apiBase}/api/processes`);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    processes.value = Array.isArray(data)
      ? data.map(normalizeProcess)
      : Array.isArray(data.processes)
        ? data.processes.map(normalizeProcess)
        : [];
    applyPortsToProcesses();
  } catch (err) {
    appendLog(`[error] Failed to load processes: ${err.message}`);
  } finally {
    loading.value = false;
  }
}

async function fetchEcosystemFiles() {
  try {
    const res = await fetch(`${apiBase}/api/ecosystem/files`);
    if (!res.ok) return;
    const data = await res.json();
    if (Array.isArray(data.files)) {
      ecosystemFiles.value = data.files;
    }
  } catch (_) {}
}

async function selectEcosystemFile(filePath) {
  if (!filePath) return;
  ecosystemPath.value = filePath;
  try {
    const res = await fetch(`${apiBase}/api/ecosystem?path=${encodeURIComponent(filePath)}`);
    if (!res.ok) return;
    const data = await res.json();
    if (data.path) ecosystemPath.value = data.path;
    if (typeof data.content === "string") ecosystemContent.value = data.content;
  } catch (err) {
    appendLog(`[error] Failed to load '${filePath}': ${err.message}`);
  }
}

async function fetchEcosystem() {
  try {
    const query = ecosystemPath.value
      ? `?path=${encodeURIComponent(ecosystemPath.value)}`
      : "";
    const res = await fetch(`${apiBase}/api/ecosystem${query}`);
    if (!res.ok) return;
    const data = await res.json();
    if (data.path) ecosystemPath.value = data.path;
    if (typeof data.content === "string") ecosystemContent.value = data.content;
  } catch (err) {
    appendLog(`[error] Failed to load ecosystem config: ${err.message}`);
  }
}

async function applyEcosystemConfig() {
  applyingEcosystem.value = true;
  ecosystemStatus.value = "Writing & applying ecosystem.config.js...";
  try {
    const res = await fetch(`${apiBase}/api/ecosystem`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        path: ecosystemPath.value,
        content: ecosystemContent.value,
      }),
    });
    const data = await res.json();
    if (!res.ok || data.status === "error") {
      throw new Error(data.output || `HTTP ${res.status}`);
    }
    ecosystemStatus.value = data.output?.trim() || "Applied & saved to PM2.";
    addToast("Ecosystem Applied", "Saved and updated PM2 process configuration", "success");
    appendLog(`[ecosystem] ${ecosystemStatus.value}`);
    await Promise.all([fetchProcesses(), fetchEcosystemFiles()]);
  } catch (err) {
    ecosystemStatus.value = `Failed: ${err.message}`;
    addToast("Ecosystem Error", err.message, "error");
    appendLog(`[error] Ecosystem apply failed: ${err.message}`);
  } finally {
    applyingEcosystem.value = false;
  }
}

async function fetchServiceLogs(name, file = "") {
  selectedServiceLog.value = name;
  logViewMode.value = "service";
  activeTab.value = "logs";
  try {
    const params = new URLSearchParams({ lines: "200" });
    if (file) params.set("file", file);
    const res = await fetch(`${apiBase}/api/logs/${encodeURIComponent(name)}?${params}`);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    serviceLogFiles.value = Array.isArray(data.available_files) ? data.available_files : [];
    selectedLogFile.value = data.active_file || "";
    serviceLogs.value = String(data.content || "")
      .split("\n")
      .filter((line) => line.length > 0)
      .map((line) => `${line}\n`);
  } catch (err) {
    serviceLogs.value = [`[error] Failed to load logs for '${name}': ${err.message}\n`];
  }
}

function switchToLiveLogs() {
  logViewMode.value = "live";
  selectedServiceLog.value = "";
  serviceLogFiles.value = [];
  selectedLogFile.value = "";
}

async function importToEcosystem(name) {
  try {
    const res = await fetch(`${apiBase}/api/ecosystem/import/${encodeURIComponent(name)}`, {
      method: "POST",
    });
    const data = await res.json();
    if (!res.ok || data.status === "error") throw new Error(data.output || `HTTP ${res.status}`);
    await Promise.all([fetchEcosystem(), fetchEcosystemFiles()]);
    ecosystemStatus.value = data.output?.trim() || `Imported ${name} into ecosystem.config.js`;
    appendLog(`[ecosystem] ${ecosystemStatus.value}`);
    activeTab.value = "ecosystem";
  } catch (err) {
    appendLog(`[error] Import '${name}' failed: ${err.message}`);
  }
}

async function runProcessAction(action, name) {
  const actionTitle = action.charAt(0).toUpperCase() + action.slice(1);
  try {
    const res = await fetch(
      `${apiBase}/api/process/${encodeURIComponent(action)}/${encodeURIComponent(name)}`,
      { method: "POST" }
    );
    const data = await res.json();
    if (!res.ok || data.status === "error") {
      throw new Error(data.output || `HTTP ${res.status}`);
    }

    addToast(
      `${actionTitle} Service`,
      `Successfully ${action}ed '${name}'`,
      "success"
    );
    appendLog(`[${action}] ${name}: ${data.output?.trim() || data.status || "done"}`);
    await fetchProcesses();
  } catch (err) {
    addToast(
      `${actionTitle} Failed`,
      `Failed to ${action} '${name}': ${err.message}`,
      "error"
    );
    appendLog(`[error] Action '${action}' failed on '${name}': ${err.message}`);
  }
}

async function savePm2Dump() {
  saveStatus.value = "Saving PM2 dump...";
  try {
    const res = await fetch(`${apiBase}/api/pm2/save`, { method: "POST" });
    const data = await res.json();
    saveStatus.value = data.output?.trim() || "PM2 process list saved.";
    appendLog(`[pm2 save] ${saveStatus.value}`);
    setTimeout(() => { saveStatus.value = ""; }, 4000);
  } catch (err) {
    saveStatus.value = `Save failed: ${err.message}`;
    appendLog(`[error] ${saveStatus.value}`);
  }
}

async function togglePhantomKiller() {
  tweakStatus.value = "Applying Phantom Process Killer setting...";
  try {
    const res = await fetch(`${apiBase}/api/tweaks/phantom-killer`, { method: "POST" });
    const data = await res.json();
    if (res.ok && data.status === "ok") {
      phantomKillerDisabled.value = true;
      tweakStatus.value = data.output || "Phantom Process Killer disabled.";
    } else {
      tweakStatus.value = data.output || "Failed to update setting.";
    }
    appendLog(`[tweak] ${tweakStatus.value}`);
  } catch (err) {
    tweakStatus.value = `Error: ${err.message}`;
    appendLog(`[error] ${tweakStatus.value}`);
  }
}

function sendLogCommand() {
  const cmd = signalInput.value.trim();
  if (!cmd) return;
  appendLog(`$ ${cmd}`);
  if (socket && socket.readyState === WebSocket.OPEN) socket.send(cmd);
  signalInput.value = "";
}

function clearLogs() {
  if (logViewMode.value === "service") {
    serviceLogs.value = [];
  } else {
    logs.value = [];
  }
}

function connectWebSocket() {
  if (socket) socket.close();
  try {
    socket = new WebSocket(getWsUrl());
    socket.onopen = () => {
      wsConnected.value = true;
      appendLog("[ws] Connected to live PM2 log stream.");
    };
    socket.onmessage = (event) => {
      appendLog(String(event.data));
    };
    socket.onerror = () => {
      wsConnected.value = false;
    };
    socket.onclose = () => {
      wsConnected.value = false;
      appendLog("[ws] Log stream disconnected.");
    };
  } catch (err) {
    wsConnected.value = false;
    appendLog(`[ws] Connection failed: ${err.message}`);
  }
}

function toggleTheme() {
  isDarkMode.value = !isDarkMode.value;
  localStorage.setItem("tsm_theme", isDarkMode.value ? "dark" : "light");
  applyTheme();
}

function setViewMode(mode) {
  viewMode.value = mode;
  localStorage.setItem("tsm_view_mode", mode);
}

function applyTheme() {
  if (isDarkMode.value) {
    document.documentElement.classList.add("dark");
  } else {
    document.documentElement.classList.remove("dark");
  }
}

const runningCount = computed(() => processes.value.filter((p) => p.status === "Running").length);

onMounted(async () => {
  applyTheme();
  await fetchEcosystemPorts();
  await Promise.all([fetchProcesses(), fetchSystemTelemetry(), fetchEcosystemFiles()]);
  fetchEcosystem();
  connectWebSocket();
  pollTimer = setInterval(async () => {
    await fetchEcosystemPorts();
    await Promise.all([fetchProcesses(), fetchSystemTelemetry()]);
  }, 8000);
});

onUnmounted(() => {
  if (pollTimer) clearInterval(pollTimer);
  if (socket) socket.close();
});
</script>

<template>
  <div class="min-h-screen bg-slate-50 text-slate-900 dark:bg-[#090d16] dark:text-slate-100 flex flex-col transition-colors selection:bg-orange-500/30 selection:text-orange-200">
    <Navbar
      v-model:activeTab="activeTab"
      :isDarkMode="isDarkMode"
      :viewMode="viewMode"
      @toggleTheme="toggleTheme"
      @setViewMode="setViewMode"
      :processesCount="processes.length"
      :runningCount="runningCount"
      :apiBase="apiBase"
      :cpuLoad="cpuLoad"
      :ramUsage="ramUsage"
      :rootStatus="rootStatus"
      :phantomKillerDisabled="phantomKillerDisabled"
      :wsConnected="wsConnected"
      :tailscaleUp="tailscaleUp"
      :loading="loading"
      @refresh="fetchProcesses"
      @save="savePm2Dump"
    />

    <main class="flex-1 max-w-7xl w-full mx-auto px-4 py-5 space-y-4">
      <div v-if="saveStatus" class="px-3.5 py-2.5 rounded-xl bg-emerald-500/10 border border-emerald-500/30 text-xs font-mono text-emerald-300">
        {{ saveStatus }}
      </div>

      <ServicesTab
        v-if="activeTab === 'processes'"
        :processes="processes"
        :viewMode="viewMode"
        @viewLogs="fetchServiceLogs"
        @action="runProcessAction"
        @import="importToEcosystem"
        @openEcosystem="activeTab = 'ecosystem'"
      />

      <EcosystemTab
        v-else-if="activeTab === 'ecosystem'"
        v-model:ecosystemPath="ecosystemPath"
        v-model:ecosystemContent="ecosystemContent"
        :ecosystemStatus="ecosystemStatus"
        :applyingEcosystem="applyingEcosystem"
        :ecosystemFiles="ecosystemFiles"
        @loadTemplate="ecosystemContent = wismedTemplate"
        @reloadFile="fetchEcosystem"
        @applyConfig="applyEcosystemConfig"
        @selectFile="selectEcosystemFile"
      />

      <LogsTab
        v-else-if="activeTab === 'logs'"
        v-model:signalInput="signalInput"
        :logs="logs"
        :serviceLogs="serviceLogs"
        :logViewMode="logViewMode"
        :selectedServiceLog="selectedServiceLog"
        :serviceLogFiles="serviceLogFiles"
        :selectedLogFile="selectedLogFile"
        @sendCommand="sendLogCommand"
        @clearLogs="clearLogs"
        @reconnect="connectWebSocket"
        @switchToLive="switchToLiveLogs"
        @selectLogFile="(file) => fetchServiceLogs(selectedServiceLog, file)"
      />

      <TweaksTab
        v-else-if="activeTab === 'tweaks'"
        :phantomKillerDisabled="phantomKillerDisabled"
        :tweakStatus="tweakStatus"
        :rootStatus="rootStatus"
        :selinuxMode="selinuxMode"
        :wakeLockActive="wakeLockActive"
        @togglePhantomKiller="togglePhantomKiller"
      />

      <ScriptTab
        v-else-if="activeTab === 'script'"
        v-model:bootScriptContent="bootScriptContent"
      />
    </main>

    <!-- Toast Popup Notifications -->
    <ToastContainer :toasts="toasts" @remove="removeToast" />
  </div>
</template>