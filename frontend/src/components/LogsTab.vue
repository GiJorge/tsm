<script setup>
import { Terminal } from "lucide-vue-next";

defineProps({
  logs: Array,
  signalInput: String,
});

defineEmits(["update:signalInput", "sendCommand", "clearLogs", "reconnect"]);
</script>

<template>
  <section class="rounded-2xl border border-slate-800/90 bg-[#0d1322] overflow-hidden shadow-xl">
    <div class="flex flex-wrap items-center justify-between gap-2 px-4 py-3 border-b border-slate-800 bg-[#10182b]">
      <div class="flex items-center gap-2 text-xs font-mono text-slate-300">
        <Terminal class="w-4 h-4 text-orange-400 shrink-0" />
        <span>pm2 logs --raw</span>
      </div>
      <div class="flex items-center gap-2">
        <button
          @click="$emit('reconnect')"
          class="px-2.5 py-1 rounded-lg text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 transition cursor-pointer"
        >
          Reconnect
        </button>
        <button
          @click="$emit('clearLogs')"
          class="px-2.5 py-1 rounded-lg text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 transition cursor-pointer"
        >
          Clear
        </button>
      </div>
    </div>

    <pre class="p-4 font-mono text-xs leading-relaxed text-emerald-300 bg-[#070b12] h-[400px] overflow-y-auto whitespace-pre-wrap">{{ logs.join("") || "[waiting for live log output...]\n" }}</pre>

    <form @submit.prevent="$emit('sendCommand')" class="flex items-center gap-2 p-3 border-t border-slate-800 bg-[#10182b]">
      <span class="font-mono text-xs text-orange-400 pl-1">$</span>
      <input
        :value="signalInput"
        @input="$emit('update:signalInput', $event.target.value)"
        type="text"
        placeholder="Send message over WebSocket..."
        class="flex-1 bg-[#070b12] border border-slate-700/80 rounded-xl px-3 py-2 text-xs font-mono text-slate-100 placeholder:text-slate-500 focus:outline-none focus:border-orange-500"
      />
      <button
        type="submit"
        class="px-4 py-2 rounded-xl text-xs font-medium bg-orange-500 hover:bg-orange-400 text-white transition cursor-pointer"
      >
        Send
      </button>
    </form>
  </section>
</template>