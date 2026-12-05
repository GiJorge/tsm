<script setup>

import { computed } from "vue";
import { Play, Square, RotateCw, Trash2, FileCode,ExternalLink } from "lucide-vue-next";

const props = defineProps({
  proc: Object,
});

defineEmits(["action", "import"]);

const serviceUrl = computed(() => {
  const port = Number(props.proc?.port);
  if (!port) return null;
  return `${window.location.protocol}//${window.location.hostname}:${port}`;
});



function statusPillClasses(status) {
  if (status === "Running") return "bg-emerald-500/10 text-emerald-400 border-emerald-500/30";
  if (status === "Errored") return "bg-rose-500/10 text-rose-400 border-rose-500/30";
  return "bg-amber-500/10 text-amber-400 border-amber-500/30";
}

function statusDotClass(status) {
  if (status === "Running") return "bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.7)]";
  if (status === "Errored") return "bg-rose-400 shadow-[0_0_8px_rgba(251,113,133,0.7)]";
  return "bg-amber-400";
}
</script>

<template>
  <article class="group rounded-2xl border border-slate-800/90 bg-gradient-to-b from-[#10182b] to-[#0c1220] p-4 hover:border-slate-700 transition flex flex-col justify-between gap-4 shadow-lg shadow-black/20">
    <div class="space-y-3.5">
      <div class="flex items-start justify-between gap-3">
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <span class="w-2 h-2 rounded-full shrink-0" :class="statusDotClass(proc.status)" />
            <h2 class="font-semibold text-base text-white truncate">{{ proc.name }}</h2>
            <span class="text-[11px] font-mono px-1.5 py-0.5 rounded bg-slate-800/90 text-slate-400 border border-slate-700/60">
              #{{ proc.pm_id }}
            </span>
          </div>
          <p class="text-xs font-mono text-slate-400 mt-1">
            {{ proc.type }} · PID {{ proc.pid ?? "—" }}
          </p>
        </div>

        <span
          class="text-[11px] font-medium px-2.5 py-1 rounded-full border shrink-0"
          :class="statusPillClasses(proc.status)"
        >
          {{ proc.status }}
        </span>
      </div>

      <!-- Metrics -->
      <div class="grid grid-cols-3 gap-2 rounded-xl bg-[#080c14]/90 border border-slate-800/80 p-2.5">
        <div class="px-1">
          <div class="text-[10px] uppercase tracking-wider text-slate-500">CPU</div>
          <div class="font-mono text-xs sm:text-sm font-semibold text-slate-200 mt-0.5">{{ proc.cpu }}</div>
        </div>
        <div class="px-1 border-x border-slate-800/80">
          <div class="text-[10px] uppercase tracking-wider text-slate-500">Memory</div>
          <div class="font-mono text-xs sm:text-sm font-semibold text-sky-300 mt-0.5">{{ proc.memory }}</div>
        </div>
        <div class="px-1">
          <div class="text-[10px] uppercase tracking-wider text-slate-500">Restarts</div>
          <div class="font-mono text-xs sm:text-sm font-semibold text-slate-200 mt-0.5">{{ proc.restarts }}</div>
        </div>
      </div>
    </div>

    <!-- Action Buttons -->
    <div class="grid grid-cols-5 gap-1.5 pt-1">
      <button
        @click="$emit('action', 'start', proc.name)"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-emerald-500/10 hover:bg-emerald-500/20 text-emerald-300 border border-emerald-500/25 transition cursor-pointer"
        title="Start Process"
      >
        <Play class="w-3.5 h-3.5 shrink-0" />
      </button>

      <button
        @click="$emit('action', 'restart', proc.name)"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-sky-500/10 hover:bg-sky-500/20 text-sky-300 border border-sky-500/25 transition cursor-pointer"
        title="Restart Process"
      >
        <RotateCw class="w-3.5 h-3.5 shrink-0" />
      </button>

      <button
        @click="$emit('action', 'stop', proc.name)"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-amber-500/10 hover:bg-amber-500/20 text-amber-300 border border-amber-500/25 transition cursor-pointer"
        title="Stop Process"
      >
        <Square class="w-3.5 h-3.5 shrink-0" />
      </button>

   <a
  v-if="serviceUrl"
  :href="serviceUrl"
  target="_blank"
  rel="noopener noreferrer"
  class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-violet-500/15 hover:bg-violet-500/25 text-violet-200 border border-violet-500/35 transition"
  :title="`Open ${proc.name} (${serviceUrl})`"
>
  <ExternalLink class="w-3.5 h-3.5 shrink-0" />
  <span class="font-mono">:{{ proc.port }}</span>
</a>
<button
  v-else
  @click="$emit('import', proc.name)"
  class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-violet-500/10 hover:bg-violet-500/20 text-violet-300 border border-violet-500/25 transition cursor-pointer"
  title="Add/update this service in ecosystem.config.js"
>
  <FileCode class="w-3.5 h-3.5 shrink-0" />
  <span>+</span>
</button>

      <button
        @click="$emit('action', 'delete', proc.name)"
        class="inline-flex items-center justify-center py-2 px-2 rounded-xl text-xs font-medium bg-rose-500/10 hover:bg-rose-500/20 text-rose-300 border border-rose-500/25 transition cursor-pointer"
        title="Delete Process"
      >
        <Trash2 class="w-3.5 h-3.5 shrink-0" />
      </button>
    </div>
  </article>
</template>