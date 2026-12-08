<script setup>
import { computed } from "vue";

const props = defineProps({
  logs: { type: Array, default: () => [] },
  serviceLogs: { type: Array, default: () => [] },
  logViewMode: { type: String, default: "live" },
  selectedServiceLog: { type: String, default: "" },
  serviceLogFiles: { type: Array, default: () => [] },
  selectedLogFile: { type: String, default: "" },
  signalInput: { type: String, default: "" },
});

defineEmits([
  "update:signalInput",
  "sendCommand",
  "clearLogs",
  "reconnect",
  "switchToLive",
  "selectLogFile",
]);

const displayedLogs = computed(() =>
  props.logViewMode === "service" ? props.serviceLogs : props.logs
);
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-2 text-xs font-mono">
        <span class="px-2.5 py-1 rounded-lg dark:bg-slate-800 dark:text-slate-200">
          {{ logViewMode === "service" ? `Service: ${selectedServiceLog}` : "Live Stream (pm2 logs --raw)" }}
        </span>
        <select
          v-if="logViewMode === 'service' && serviceLogFiles.length"
          :value="selectedLogFile"
          @change="$emit('selectLogFile', $event.target.value)"
          class="px-2 py-1 rounded-lg dark:bg-slate-900 border border-slate-700 dark:text-slate-200 text-xs font-mono"
        >
          <option v-for="file in serviceLogFiles" :key="file" :value="file">
            {{ file }}
          </option>
        </select>
      </div>

      <div class="flex items-center gap-2">
        <button
          v-if="logViewMode === 'service'"
          @click="$emit('switchToLive')"
          class="px-3 py-1.5 rounded-xl text-xs font-medium dark:bg-emerald-500/15 hover:bg-emerald-500/25 dark:text-emerald-300 border border-emerald-500/30 cursor-pointer"
        >
          Back to Live Stream
        </button>
        <button
          @click="$emit('clearLogs')"
          class="px-3 py-1.5 rounded-xl text-xs font-medium dark:bg-slate-800 hover:bg-slate-400 dark:text-slate-300 border border-slate-300 cursor-pointer"
        >
          Clear
        </button>
      </div>
    </div>

    <div class="rounded-2xl border border-slate-800 dark:bg-[#080c14] p-4 font-mono text-xs dark:text-slate-200 max-h-[65vh] overflow-y-auto whitespace-pre-wrap">
      <div v-for="(line, idx) in displayedLogs" :key="idx">{{ line }}</div>
    </div>
  </div>
</template>