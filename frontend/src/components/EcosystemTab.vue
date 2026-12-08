<script setup>
import { computed, ref, watch } from "vue";
import {
  FileCode,
  Search,
  RefreshCw,
  Play,
  Code2,
  SlidersHorizontal,
  ChevronDown,
  ChevronUp,
  Plus,
  Trash2,
  X,
  ArrowUpDown,
} from "lucide-vue-next";

const props = defineProps({
  ecosystemPath: { type: String, default: "" },
  ecosystemContent: { type: String, default: "" },
  ecosystemStatus: { type: String, default: "" },
  applyingEcosystem: { type: Boolean, default: false },
  ecosystemFiles: { type: Array, default: () => [] },
  priorityList: { type: Array, default: () => [] },
});

const emit = defineEmits([
  "update:ecosystemPath",
  "update:ecosystemContent",
  "loadTemplate",
  "reloadFile",
  "applyConfig",
  "selectFile",
]);

const mode = ref("visual"); // "visual" | "raw"
const searchQuery = ref("");
const selectedAppName = ref("");
const expandedApps = ref({});
const parseError = ref("");
const draftApps = ref([]);
const textareaRef = ref(null);
let lastEmittedContent = "";

function extractAppsArrayLiteral(source) {
  const appsIdx = source.search(/\bapps\s*:/);
  if (appsIdx === -1) return null;
  const startBracket = source.indexOf("[", appsIdx);
  if (startBracket === -1) return null;

  let depth = 0;
  let inSingle = false;
  let inDouble = false;
  let inTemplate = false;
  let inLineComment = false;
  let inBlockComment = false;
  let escaped = false;

  for (let i = startBracket; i < source.length; i++) {
    const ch = source[i];
    const next = source[i + 1];

    if (inLineComment) {
      if (ch === "\n") inLineComment = false;
      continue;
    }
    if (inBlockComment) {
      if (ch === "*" && next === "/") {
        inBlockComment = false;
        i++;
      }
      continue;
    }
    if (escaped) {
      escaped = false;
      continue;
    }
    if (ch === "\\") {
      escaped = true;
      continue;
    }
    if (!inSingle && !inDouble && !inTemplate) {
      if (ch === "/" && next === "/") {
        inLineComment = true;
        i++;
        continue;
      }
      if (ch === "/" && next === "*") {
        inBlockComment = true;
        i++;
        continue;
      }
    }
    if (ch === "'" && !inDouble && !inTemplate) inSingle = !inSingle;
    else if (ch === '"' && !inSingle && !inTemplate) inDouble = !inDouble;
    else if (ch === "`" && !inSingle && !inDouble) inTemplate = !inTemplate;
    else if (!inSingle && !inDouble && !inTemplate) {
      if (ch === "[") depth++;
      else if (ch === "]") {
        depth--;
        if (depth === 0) {
          return {
            literal: source.slice(startBracket, i + 1),
            start: startBracket,
            end: i + 1,
          };
        }
      }
    }
  }

  return null;
}

function extractAppsFromContent(source) {
  parseError.value = "";
  const extracted = extractAppsArrayLiteral(source);
  if (!extracted) {
    parseError.value = "Could not locate an `apps: [ ... ]` array. Use Raw JS mode.";
    return [];
  }

  try {
    const parsed = new Function(`"use strict"; return (${extracted.literal});`)();
    if (!Array.isArray(parsed)) {
      parseError.value = "`apps` did not evaluate to an array. Use Raw JS mode.";
      return [];
    }
return parsed
  .filter((app) => app && typeof app === "object")
  .map((app, idx) => ({
    _key: `${app.name || "app"}-${idx}`,
    name: String(app.name ?? `app-${idx}`),
    script: String(app.script ?? ""),
    cwd: String(app.cwd ?? ""),
    interpreter: String(app.interpreter ?? "none"),
    autorestart: app.autorestart !== false,
    restart_delay: Number(app.restart_delay ?? 5000),
    port: app.port ?? "",
    icon: app.icon ?? "",
    envEntries: Object.entries(app.env && typeof app.env === "object" ? app.env : {}).map(
      ([k, v], eIdx) => ({ id: `${idx}-${eIdx}`, key: String(k), value: String(v) })
    ),
  }));
  } catch (err) {
    parseError.value = `Dynamic JS syntax/expression in config (${err.message}). Raw JS mode is active for safety.`;
    return [];
  }
}

function serializeAppsToContent(appsList, originalSource) {
  const formattedApps = appsList
    .map((app) => {
      const envObj = {};
      for (const entry of app.envEntries || []) {
        const k = entry.key.trim();
        if (k) envObj[k] = entry.value;
      }

      const lines = [
        `    {`,
        `      name: ${JSON.stringify(app.name)},`,
        `      script: ${JSON.stringify(app.script)},`,
      ];
      if (app.cwd) lines.push(`      cwd: ${JSON.stringify(app.cwd)},`);
      if (app.interpreter) lines.push(`      interpreter: ${JSON.stringify(app.interpreter)},`);
      if (app.port !== "" && app.port !== null && app.port !== undefined) {
        const numPort = Number(app.port);
        lines.push(`      port: ${Number.isNaN(numPort) ? JSON.stringify(String(app.port)) : numPort},`);
      }
      if (app.icon) lines.push(`      icon: ${JSON.stringify(app.icon)},`);
      lines.push(`      autorestart: ${Boolean(app.autorestart)},`);
      lines.push(`      restart_delay: ${Number(app.restart_delay) || 0},`);
      if (Object.keys(envObj).length > 0) {
        const envLines = Object.entries(envObj).map(
          ([k, v]) => `        ${JSON.stringify(k)}: ${JSON.stringify(v)}`
        );
        lines.push(`      env: {\n${envLines.join(",\n")}\n      },`);
      }
      lines.push(`    }`);
      return lines.join("\n");
    })
    .join(",\n");

  const replacement = `[\n${formattedApps}\n  ]`;
  const extracted = extractAppsArrayLiteral(originalSource);
  if (extracted) {
    return (
      originalSource.slice(0, extracted.start) +
      replacement +
      originalSource.slice(extracted.end)
    );
  }

  return `module.exports = {\n  apps: ${replacement}\n};\n`;
}

watch(
  () => props.ecosystemContent,
  (val) => {
    if (val === lastEmittedContent) return;
    const parsed = extractAppsFromContent(val || "");
    if (!parseError.value) {
      draftApps.value = parsed;
      if (parsed.length && Object.keys(expandedApps.value).length === 0) {
        expandedApps.value[parsed[0]._key] = true;
      }
    } else {
      mode.value = "raw";
    }
  },
  { immediate: true }
);

function syncVisualToParent() {
  if (parseError.value) return;
  const updated = serializeAppsToContent(draftApps.value, props.ecosystemContent || "");
  lastEmittedContent = updated;
  emit("update:ecosystemContent", updated);
}

function sortAppsByPriority() {
  if (!Array.isArray(props.priorityList) || props.priorityList.length === 0) return;
  const rankMap = new Map(props.priorityList.map((name, idx) => [name, idx]));
  draftApps.value = [...draftApps.value].sort((a, b) => {
    const rankA = rankMap.has(a.name) ? rankMap.get(a.name) : Number.MAX_SAFE_INTEGER;
    const rankB = rankMap.has(b.name) ? rankMap.get(b.name) : Number.MAX_SAFE_INTEGER;
    if (rankA !== rankB) return rankA - rankB;
    return a.name.localeCompare(b.name);
  });
  syncVisualToParent();
}

function addNewApp() {
  const idx = draftApps.value.length + 1;
  const key = `new-app-${Date.now()}`;
  draftApps.value.push({
    _key: key,
    name: `service-${idx}`,
    script: "./binary",
    cwd: "/data/data/com.termux/files/home",
    interpreter: "none",
    autorestart: true,
    restart_delay: 5000,
    port: "",
    icon: "",
    envEntries: [],
  });
  expandedApps.value[key] = true;
  syncVisualToParent();
}

function removeApp(targetApp) {
  const realIdx = draftApps.value.findIndex((item) => item._key === targetApp._key);
  if (realIdx === -1) return;
  draftApps.value.splice(realIdx, 1);
  syncVisualToParent();
}

function addEnvRow(app) {
  app.envEntries.push({ id: `${Date.now()}-${Math.random()}`, key: "", value: "" });
  syncVisualToParent();
}

function removeEnvRow(app, idx) {
  app.envEntries.splice(idx, 1);
  syncVisualToParent();
}


const filteredApps = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  return (draftApps.value || []).filter((app) => {
    if (!app || typeof app !== "object") return false;
    if (selectedAppName.value && app.name !== selectedAppName.value) return false;
    if (!q) return true;
    const envMatch = (app.envEntries || []).some(
      (e) =>
        e &&
        (String(e.key || "").toLowerCase().includes(q) ||
          String(e.value || "").toLowerCase().includes(q))
    );
    return (
      String(app.name || "").toLowerCase().includes(q) ||
      String(app.script || "").toLowerCase().includes(q) ||
      String(app.cwd || "").toLowerCase().includes(q) ||
      String(app.port ?? "").toLowerCase().includes(q) ||
      envMatch
    );
  });
});

function jumpToApp(app) {
  expandedApps.value[app._key] = true;
  if (mode.value === "raw" && textareaRef.value) {
    const needle = app.name;
    const pos = (props.ecosystemContent || "").indexOf(needle);
    if (pos >= 0) {
      textareaRef.value.focus();
      textareaRef.value.setSelectionRange(pos, pos + needle.length);
    }
  } else {
    const el = document.getElementById(`eco-app-${app._key}`);
    if (el) el.scrollIntoView({ behavior: "smooth", block: "nearest" });
  }
}
</script>

<template>
  <section class="space-y-4">
    <!-- Top Path & Mode Switcher -->
    <div class="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#10182b] p-4 space-y-3">
      <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-3">
        <div class="flex-1 min-w-0 space-y-1">
          <label class="block text-[11px] font-mono uppercase tracking-wider text-slate-500">
            Config File Path
          </label>
          <div class="flex flex-col sm:flex-row gap-2">
            <select
              :value="ecosystemPath"
              @change="$emit('selectFile', $event.target.value)"
              class="sm:w-72 rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-2 text-xs font-mono text-slate-800 dark:text-slate-200 focus:outline-none focus:border-orange-500"
            >
              <option v-if="ecosystemPath && !ecosystemFiles.includes(ecosystemPath)" :value="ecosystemPath">
                {{ ecosystemPath }}
              </option>
              <option v-for="file in ecosystemFiles" :key="file" :value="file">
                {{ file }}
              </option>
            </select>

            <input
              :value="ecosystemPath"
              @input="$emit('update:ecosystemPath', $event.target.value)"
              type="text"
              class="flex-1 min-w-0 rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-2 text-xs font-mono text-slate-800 dark:text-slate-200 focus:outline-none focus:border-orange-500"
            />
          </div>
        </div>

        <div class="flex items-center gap-1.5 bg-slate-100 dark:bg-[#080c14] p-1 rounded-xl border border-slate-200 dark:border-slate-800 self-start lg:self-end shrink-0">
          <button
            @click="mode = 'visual'"
            :disabled="Boolean(parseError)"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer disabled:opacity-40"
            :class="mode === 'visual' ? 'bg-orange-500 text-white' : 'text-slate-600 dark:text-slate-300'"
          >
            <SlidersHorizontal class="w-3.5 h-3.5" />
            Apps Form
          </button>
          <button
            @click="mode = 'raw'"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer"
            :class="mode === 'raw' ? 'bg-orange-500 text-white' : 'text-slate-600 dark:text-slate-300'"
          >
            <Code2 class="w-3.5 h-3.5" />
            Raw JS
          </button>
        </div>
      </div>

      <!-- Search & Quick App Jump Bar -->
      <div class="flex flex-col sm:flex-row items-stretch sm:items-center gap-2.5 pt-1">
        <div class="relative flex-1">
          <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
          <input
            v-model="searchQuery"
            type="text"
            placeholder="Search by service name, script, cwd, port, or env..."
            class="w-full pl-9 pr-8 py-2 rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 text-xs text-slate-800 dark:text-slate-200 focus:outline-none focus:border-orange-500"
          />
          <button
            v-if="searchQuery"
            @click="searchQuery = ''"
            class="absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-200 cursor-pointer"
            title="Clear search"
          >
            <X class="w-3.5 h-3.5" />
          </button>
        </div>

        <select
          v-model="selectedAppName"
          class="rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-2 text-xs font-mono text-slate-800 dark:text-slate-200 focus:outline-none focus:border-orange-500"
        >
          <option value="">All Apps ({{ draftApps.length }})</option>
          <option v-for="app in draftApps" :key="app._key" :value="app.name">
            {{ app.name }}
          </option>
        </select>

        <button
          v-if="mode === 'visual' && !parseError && priorityList.length"
          @click="sortAppsByPriority"
          type="button"
          class="inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-xl text-xs font-medium bg-sky-500/15 hover:bg-sky-500/25 text-sky-600 dark:text-sky-300 border border-sky-500/30 transition cursor-pointer shrink-0"
          title="Reorder apps in config to match priority list"
        >
          <ArrowUpDown class="w-3.5 h-3.5" />
          Sort by Priority
        </button>

        <button
          v-if="mode === 'visual' && !parseError"
          @click="addNewApp"
          type="button"
          class="inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-xl text-xs font-medium bg-emerald-500/15 hover:bg-emerald-500/25 text-emerald-600 dark:text-emerald-300 border border-emerald-500/30 transition cursor-pointer shrink-0"
        >
          <Plus class="w-3.5 h-3.5" />
          Add App
        </button>
      </div>

      <!-- Quick Jump Chips -->
      <div
        v-if="draftApps.length"
        class="flex items-center gap-1.5 overflow-y-auto scrollbar-thin scrollbar-thumb-slate-400 scrollbar-track-slate-100 dark:scrollbar-thumb-slate-600 dark:scrollbar-track-slate-900 pb-1"
      >
        <span class="text-[11px] font-mono text-slate-500 shrink-0 mr-1">Jump:</span>
        <button
          v-for="app in draftApps"
          :key="`jump-${app._key}`"
          @click="jumpToApp(app)"
          type="button"
          class="px-2.5 py-1 rounded-lg text-[11px] font-mono bg-slate-100 dark:bg-[#080c14] hover:bg-orange-500/15 hover:text-orange-400 text-slate-600 dark:text-slate-300 border border-slate-200 dark:border-slate-800 transition shrink-0 cursor-pointer"
        >
          {{ app.name }}
        </button>
      </div>
    </div>

    <!-- Fallback Notice if Dynamic JS Couldn't Be Parsed Into Form -->
    <div
      v-if="parseError"
      class="rounded-xl border border-amber-500/30 bg-amber-500/10 px-3.5 py-2.5 text-xs text-amber-200"
    >
      {{ parseError }}
    </div>

    <!-- VISUAL APPS FORM MODE -->
    <div v-if="mode === 'visual' && !parseError" class="space-y-3">
      <div class="text-xs font-mono text-slate-500">
        Showing {{ filteredApps.length }} of {{ draftApps.length }} configured services
      </div>

      <div
        v-for="app in filteredApps"
        :key="app._key"
        :id="`eco-app-${app._key}`"
        class="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#10182b] overflow-hidden"
      >
        <div
          @click="expandedApps[app._key] = !expandedApps[app._key]"
          class="flex items-center justify-between gap-3 px-4 py-3 cursor-pointer hover:bg-slate-50 dark:hover:bg-slate-800/40 transition"
        >
          <div class="min-w-0 flex items-center gap-2.5">
            <span class="font-semibold text-sm text-slate-900 dark:text-white truncate">{{ app.name }}</span>
            <span class="text-[11px] font-mono text-slate-500 truncate hidden sm:inline">{{ app.script }}</span>
            <span v-if="app.port" class="text-[11px] font-mono px-2 py-0.5 rounded bg-violet-500/15 text-violet-300">
              :{{ app.port }}
            </span>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <button
              @click.stop="removeApp(app)"
              type="button"
              class="p-1.5 rounded-lg text-rose-400 hover:bg-rose-500/15 cursor-pointer"
              title="Remove app"
            >
              <Trash2 class="w-3.5 h-3.5" />
            </button>
            <component
              :is="expandedApps[app._key] ? ChevronUp : ChevronDown"
              class="w-4 h-4 text-slate-400"
            />
          </div>
        </div>

        <div v-if="expandedApps[app._key]" class="px-4 pb-4 pt-2 border-t border-slate-200 dark:border-slate-800/80 space-y-3">
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
            <div>
              <label class="block text-[11px] font-mono text-slate-500 mb-1">Name</label>
              <input
                v-model="app.name"
                @input="syncVisualToParent"
                type="text"
                class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-1.5 text-xs font-mono"
              />
            </div>
            <div>
              <label class="block text-[11px] font-mono text-slate-500 mb-1">Script / Binary</label>
              <input
                v-model="app.script"
                @input="syncVisualToParent"
                type="text"
                class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-1.5 text-xs font-mono"
              />
            </div>
            <div>
              <label class="block text-[11px] font-mono text-slate-500 mb-1">Working Directory (`cwd`)</label>
              <input
                v-model="app.cwd"
                @input="syncVisualToParent"
                type="text"
                class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-1.5 text-xs font-mono"
              />
            </div>
            <div>
              <label class="block text-[11px] font-mono text-slate-500 mb-1">Interpreter</label>
              <input
                v-model="app.interpreter"
                @input="syncVisualToParent"
                type="text"
                class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-1.5 text-xs font-mono"
              />
            </div>
            <div>
              <label class="block text-[11px] font-mono text-slate-500 mb-1">Restart Delay (ms)</label>
              <input
                v-model.number="app.restart_delay"
                @input="syncVisualToParent"
                type="number"
                class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-1.5 text-xs font-mono"
              />
            </div>
            <div>
              <label class="block text-[11px] font-mono text-slate-500 mb-1">Port (optional)</label>
              <input
                v-model="app.port"
                @input="syncVisualToParent"
                type="text"
                placeholder="e.g. 8080"
                class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-3 py-1.5 text-xs font-mono"
              />
            </div>
          </div>

          <label class="inline-flex items-center gap-2 text-xs text-slate-600 dark:text-slate-300 cursor-pointer">
            <input
              v-model="app.autorestart"
              @change="syncVisualToParent"
              type="checkbox"
              class="rounded border-slate-600"
            />
            Autorestart on exit
          </label>

          <!-- Environment Variables -->
          <div class="space-y-2 pt-1">
            <div class="flex items-center justify-between">
              <span class="text-[11px] font-mono uppercase tracking-wider text-slate-500">Environment (`env`)</span>
              <button
                @click="addEnvRow(app)"
                type="button"
                class="text-xs font-medium text-orange-400 hover:text-orange-300 cursor-pointer"
              >
                + Add Variable
              </button>
            </div>
            <div
              v-for="(envRow, eIdx) in app.envEntries"
              :key="envRow.id"
              class="flex items-center gap-2"
            >
              <input
                v-model="envRow.key"
                @input="syncVisualToParent"
                type="text"
                placeholder="KEY"
                class="w-2/5 rounded-lg bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-2.5 py-1.5 text-xs font-mono"
              />
              <input
                v-model="envRow.value"
                @input="syncVisualToParent"
                type="text"
                placeholder="VALUE"
                class="flex-1 rounded-lg bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 px-2.5 py-1.5 text-xs font-mono"
              />
              <button
                @click="removeEnvRow(app, eIdx)"
                type="button"
                class="p-1.5 text-slate-400 hover:text-rose-400 cursor-pointer"
              >
                <Trash2 class="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- RAW JS EDITOR MODE -->
    <div v-else class="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#10182b] p-3">
      <textarea
        ref="textareaRef"
        :value="ecosystemContent"
        @input="$emit('update:ecosystemContent', $event.target.value)"
        rows="22"
        spellcheck="false"
        class="w-full rounded-xl bg-slate-50 dark:bg-[#080c14] border border-slate-200 dark:border-slate-800 p-3.5 font-mono text-xs leading-relaxed text-slate-800 dark:text-slate-200 focus:outline-none focus:border-orange-500"
      />
    </div>

    <!-- Status & Save/Apply Footer -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#10182b] p-3.5">
      <div class="text-xs font-mono text-slate-500 dark:text-slate-400 truncate">
        {{ ecosystemStatus || "Ready to edit or apply ecosystem configuration." }}
      </div>

      <div class="flex flex-wrap items-center gap-2 shrink-0">
        <button
          @click="$emit('reloadFile')"
          type="button"
          class="inline-flex items-center gap-1.5 px-3 py-2 rounded-xl text-xs font-medium bg-slate-100 dark:bg-slate-800 hover:bg-slate-200 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200 transition cursor-pointer"
        >
          <RefreshCw class="w-3.5 h-3.5" />
          Reload
        </button>

        <button
          @click="$emit('loadTemplate')"
          type="button"
          class="inline-flex items-center gap-1.5 px-3 py-2 rounded-xl text-xs font-medium bg-slate-100 dark:bg-slate-800 hover:bg-slate-200 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200 transition cursor-pointer"
        >
          <FileCode class="w-3.5 h-3.5" />
          Template
        </button>

        <button
          @click="$emit('applyConfig')"
          :disabled="applyingEcosystem"
          type="button"
          class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-medium bg-orange-500 hover:bg-orange-400 disabled:opacity-50 text-white transition cursor-pointer"
        >
          <Play class="w-3.5 h-3.5" />
          {{ applyingEcosystem ? "Applying..." : "Save & Apply" }}
        </button>
      </div>
    </div>
  </section>
</template>