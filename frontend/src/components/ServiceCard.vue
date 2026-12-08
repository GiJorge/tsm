<script setup>
import { computed, ref, watch } from "vue";
import {
  Play,
  Square,
  RotateCw,
  Trash2,
  FileCode,
  ExternalLink,
  BookOpen,
  Film,
  Bot,
  Music,
  ShieldCheck,
  Logs,
  Database,
  Globe,
  Terminal,
  Skull,
  Box,
  ScrollText,
} from "lucide-vue-next";

const props = defineProps({
  proc: Object,
  viewMode: {
    type: String,
    default: "grid",
  },
});




const killLingeringOnRestart = ref(false);
const killLingeringOnStop = ref(false);


const imgFailed = ref(false);

watch(
  () => props.proc?.icon,
  () => {
    imgFailed.value = false;
  }
);

defineEmits(["action", "import","viewLogs"]);




function isAlertStatus(status) {
  const s = String(status || "").toLowerCase();
  return (
    s.includes("stop") ||
    s.includes("error") ||
    s.includes("fail") ||
    s.includes("restart")
  );
}

function alertCardClasses(status, mode) {
  if (!isAlertStatus(status)) {
    return mode === "list"
      ? "border-slate-200 dark:border-slate-800/90 bg-white dark:bg-[#10182b] hover:border-slate-300 dark:hover:border-slate-700"
      : "border-slate-200 dark:border-slate-800/90 bg-white dark:bg-gradient-to-b dark:from-[#10182b] dark:to-[#0c1220] hover:border-slate-300 dark:hover:border-slate-700";
  }

  return mode === "list"
    ? "border-rose-500/70 dark:border-rose-500/60 bg-rose-500/15 dark:bg-rose-950/55 hover:border-rose-500"
    : "border-rose-500/70 dark:border-rose-500/60 bg-gradient-to-b from-rose-500/15 to-rose-600/10 dark:from-rose-950/60 dark:to-rose-950/35 hover:border-rose-500";
}

function statusPillClasses(status) {
  if (status === "Running") return "bg-emerald-500/10 text-emerald-400 border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-400 dark:border-emerald-500/30";
  if (isAlertStatus(status)) return "bg-rose-500/20 text-white-300 border-rose-500/50 dark:bg-rose-500/20 dark:text-rose-300 dark:border-rose-500/50";
  return "bg-amber-500/10 text-amber-400 border-amber-500/30 dark:bg-amber-500/10 dark:text-amber-400 dark:border-amber-500/30";
}

function statusDotClass(status) {
  if (status === "Running") return "bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.7)]";
  if (isAlertStatus(status)) return "bg-rose-400 shadow-[0_0_8px_rgba(251,113,133,0.85)] animate-pulse";
  return "bg-amber-400";
}

const customImageSrc = computed(() => {
  const raw = String(props.proc?.icon || "").trim();
  if (!raw) return null;
  if (raw.startsWith("http://") || raw.startsWith("https://")) return raw;
  if (raw.startsWith("/api/icons/")) return raw;
  if (raw.startsWith("icons/")) {
    return `/api/icons/${encodeURIComponent(raw.slice("icons/".length))}`;
  }
  if (!raw.includes("/")) {
    return `/api/icons/${encodeURIComponent(raw)}`;
  }
  return null;
});






const serviceUrl = computed(() => {
  const port = Number(props.proc?.port);
  if (!port) return null;
  return `${window.location.protocol}//${window.location.hostname}:${port}`;
});

const serviceIconConfig = computed(() => {
  const name = String(props.proc?.name || "").toLowerCase();

  if (name.includes("shelf") || name.includes("book") || name.includes("read")) {
    return { icon: BookOpen, classes: "bg-amber-500/15 text-amber-300 border-amber-500/30" };
  }
  if (name.includes("jellyfin") || name.includes("plex") || name.includes("media") || name.includes("video")) {
    return { icon: Film, classes: "bg-fuchsia-500/15 text-fuchsia-300 border-fuchsia-500/30" };
  }
  if (name.includes("navidrome") || name.includes("music") || name.includes("audio") || name.includes("meditat") || name.includes("swing")) {
    return { icon: Music, classes: "bg-pink-500/15 text-pink-300 border-pink-500/30" };
  }
  if (name.includes("caddy") || name.includes("proxy") || name.includes("nginx") || name.includes("tunnel")) {
    return { icon: Globe, classes: "bg-sky-500/15 text-sky-300 border-sky-500/30" };
  }
  if (name.includes("pocket") || name.includes("auth") || name.includes("id") || name.includes("tailscale")) {
    return { icon: ShieldCheck, classes: "bg-emerald-500/15 text-emerald-300 border-emerald-500/30" };
  }
  if (name.includes("backup") || name.includes("db") || name.includes("sql") || name.includes("sync")) {
    return { icon: Database, classes: "bg-violet-500/15 text-violet-300 border-violet-500/30" };
  }
  if (name.includes("tsm") || name.includes("manager") || name.includes("wismed") || name.includes("memos")) {
    return { icon: Terminal, classes: "bg-orange-500/15 text-orange-300 border-orange-500/30" };
  }
    if (name.includes("pm2-logrotate") || name.includes("manager") || name.includes("wismed") || name.includes("memos")) {
    return { icon: Logs, classes: "bg-orange-500/15 text-orange-300 border-orange-500/30" };
  }

   if (name.includes("b-agent") || name.includes("manager") || name.includes("wismed") || name.includes("memos")) {
    return { icon: Bot, classes: "bg-orange-500/15 text-orange-300 border-orange-500/30" };
  }

  


  return { icon: Box, classes: "bg-slate-800/90 text-slate-300 border-slate-700/70" };
});
</script>

<template>
  <!-- ================= GRID VIEW ================= -->
<article
  v-if="viewMode === 'grid'"
  class="group rounded-2xl border p-4 flex flex-col justify-between gap-4 shadow-md dark:shadow-lg dark:shadow-black/20 transition"
  :class="alertCardClasses(proc.status, 'grid')"
>
    <div class="space-y-3.5">
      <!-- Header Row -->
      <div class="flex items-start justify-between gap-2">
        <div class="flex items-start gap-3 min-w-0">
          <div
            class="h-16 w-16 rounded-xl border flex items-center justify-center shrink-0 overflow-hidden"
            :class="serviceIconConfig.classes"
          >
           <a
        v-if="serviceUrl || !imgFailed"
        :href="serviceUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-violet-500/15 hover:bg-violet-500/25 text-violet-700 dark:text-violet-200 border border-violet-500/35 transition"
        :title="`Open ${proc.name} (${serviceUrl})`"
      >
            <img
              v-if="customImageSrc && !imgFailed"
              :src="customImageSrc"
              :alt="`${proc.name} icon`"
              class="w-14 h-14 object-contain"
              @error="imgFailed = true"
            />
            <component v-else :is="serviceIconConfig.icon" class="w-10 h-10" />
            </a>
          </div>

          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="w-2 h-2 rounded-full shrink-0" :class="statusDotClass(proc.status)" />
              <h2 class="font-semibold text-base text-slate-900 dark:text-white truncate">{{ proc.name }}</h2>
              <span class="text-[11px] font-mono px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800/90 text-slate-600 dark:text-slate-400 border border-slate-200 dark:border-slate-700/60 shrink-0">
                #{{ proc.pm_id }}
              </span>
            </div>
            <p class="text-xs font-mono text-slate-500 dark:text-slate-400 mt-1 truncate">
              {{ proc.type }} · PID {{ proc.pid ?? "—" }}
            </p>
          </div>
        </div>

        <span
          class="text-[11px] font-medium px-2.5 py-1 rounded-full border shrink-0"
          :class="statusPillClasses(proc.status)"
        >
          {{ proc.status }}
        </span>
      </div>

      <!-- Metrics Grid -->
      <div class="grid grid-cols-3 gap-2 rounded-xl bg-slate-50 dark:bg-[#080c14]/90 border border-slate-200 dark:border-slate-800/80 p-2.5">
        <div class="px-1 min-w-0">
          <div class="text-[10px] uppercase tracking-wider text-slate-500">CPU</div>
          <div class="font-mono text-xs sm:text-sm font-semibold text-slate-800 dark:text-slate-200 mt-0.5 truncate">{{ proc.cpu }}</div>
        </div>
        <div class="px-1 border-x border-slate-200 dark:border-slate-800/80 min-w-0">
          <div class="text-[10px] uppercase tracking-wider text-slate-500">Memory</div>
          <div class="font-mono text-xs sm:text-sm font-semibold text-sky-600 dark:text-sky-300 mt-0.5 truncate">{{ proc.memory }}</div>
        </div>
        <div class="px-1 min-w-0">
          <div class="text-[10px] uppercase tracking-wider text-slate-500">Restarts</div>
          <div class="font-mono text-xs sm:text-sm font-semibold text-slate-800 dark:text-slate-200 mt-0.5 truncate">{{ proc.restarts }}</div>
        </div>
      </div>
    </div>

    <!-- Action Buttons -->
    <div class="grid grid-cols-5 gap-1.5 pt-1">
      <button
        @click="$emit('action', 'start', proc.name)"
        class="inline-flex items-center justify-center py-2 px-2 rounded-xl text-xs font-medium bg-emerald-500/10 hover:bg-emerald-500/20 text-emerald-600 dark:text-emerald-300 border border-emerald-500/25 transition cursor-pointer"
        title="Start Process"
      >
        <Play class="w-3.5 h-3.5 shrink-0" />
      </button>
<div class="inline-flex items-stretch rounded-xl overflow-hidden border border-sky-500/25"> 
<button
    @click="$emit('action', 'restart', proc.name, { killLingering: killLingeringOnRestart })"
    class="flex-1 inline-flex items-center justify-center py-2 px-1.5 text-xs font-medium bg-sky-500/10 hover:bg-sky-500/20 text-sky-600 dark:text-sky-300 transition cursor-pointer"
    :title="killLingeringOnRestart ? `Restart ${proc.name} (pkill lingering ON)` : `Restart ${proc.name}`"
  >
    <RotateCw class="w-3.5 h-3.5 shrink-0" />
  </button>
  <button
    type="button"
    @click.stop="killLingeringOnRestart = !killLingeringOnRestart"
    class="px-1.5 py-2 text-[10px] font-mono border-l border-sky-500/25 inline-flex items-center justify-center transition cursor-pointer"
    :class="
      killLingeringOnRestart
        ? 'bg-rose-500/25 text-rose-300'
        : 'bg-slate-500/10 text-slate-400 hover:text-rose-300'
    "
    :title="killLingeringOnRestart ? 'pkill lingering enabled for restart' : 'Enable pkill lingering on restart'"
  >
    <Skull class="w-3 h-3 shrink-0" />
  </button>
  </div>
  <div class="inline-flex items-stretch rounded-xl overflow-hidden border border-sky-500/25"> 
   <button
    @click="$emit('action', 'stop', proc.name, { killLingering: killLingeringOnStop })"
    class="flex-1 inline-flex items-center justify-center py-2 px-1.5 text-xs font-medium bg-amber-500/10 hover:bg-amber-500/20 text-amber-600 dark:text-amber-300 transition cursor-pointer"
    :title="killLingeringOnStop ? `Stop ${proc.name} (pkill lingering ON)` : `Stop ${proc.name}`"
  >
    <Square class="w-3.5 h-3.5 shrink-0" />
  </button>

  <button
    type="button"
    @click.stop="killLingeringOnStop = !killLingeringOnStop"
    class="px-1.5 py-2 text-[10px] font-mono border-l border-amber-500/25 inline-flex items-center justify-center transition cursor-pointer"
    :class="
      killLingeringOnStop
        ? 'bg-rose-500/25 text-rose-300'
        : 'bg-slate-500/10 text-slate-400 hover:text-rose-300'
    "
    :title="killLingeringOnStop ? 'pkill lingering enabled for stop' : 'Enable pkill lingering on stop'"
  >
    <Skull class="w-3 h-3 shrink-0" />
  </button>
</div>
      <a
        v-if="serviceUrl"
        :href="serviceUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-violet-500/15 hover:bg-violet-500/25 text-violet-700 dark:text-violet-200 border border-violet-500/35 transition"
        :title="`Open ${proc.name} (${serviceUrl})`"
      >
        <ExternalLink class="w-3.5 h-3.5 shrink-0" />
        <span class="font-mono text-[11px] truncate">:{{ proc.port }}</span>
      </a>
      <button
        v-else
        @click="$emit('import', proc.name)"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-violet-500/10 hover:bg-violet-500/20 text-violet-600 dark:text-violet-300 border border-violet-500/25 transition cursor-pointer"
        title="Add/update this service in ecosystem.config.js"
      >
        <FileCode class="w-3.5 h-3.5 shrink-0" />
        <span>+</span>
      </button>
<button
  @click="$emit('viewLogs', proc.name)"
  class="inline-flex items-center justify-center py-2 px-2 rounded-xl text-xs font-medium bg-indigo-500/10 hover:bg-indigo-500/20 text-indigo-600 dark:text-indigo-300 border border-indigo-500/25 transition cursor-pointer"
  :title="`View ${proc.name} logs`"
>
  <ScrollText class="w-3.5 h-3.5 shrink-0" />
</button>
      <button
        @click="$emit('action', 'delete', proc.name)"
        class="inline-flex items-center justify-center py-2 px-2 rounded-xl text-xs font-medium bg-rose-500/10 hover:bg-rose-500/20 text-rose-600 dark:text-rose-300 border border-rose-500/25 transition cursor-pointer"
        title="Delete Process"
      >
        <Trash2 class="w-3.5 h-3.5 shrink-0" />
      </button>
    </div>
  </article>

  <!-- ================= LIST VIEW ================= -->
<article
  v-else
  class="group rounded-xl border p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3 shadow-sm transition"
  :class="alertCardClasses(proc.status, 'list')"
>
    <!-- Left: Icon & Info -->
    <div class="flex items-center gap-3 min-w-0 flex-1">
      <div
        class="h-12 w-12 rounded-xl border flex items-center justify-center shrink-0 overflow-hidden"
        :class="serviceIconConfig.classes"
      >
       <a
        v-if="serviceUrl  || !imgFailed"
        :href="serviceUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="inline-flex items-center justify-center gap-1 py-2 px-2 rounded-xl text-xs font-medium bg-violet-500/15 hover:bg-violet-500/25 text-violet-700 dark:text-violet-200 border border-violet-500/35 transition"
        :title="`Open ${proc.name} (${serviceUrl})`"
      >
        <img
          v-if="customImageSrc && !imgFailed"
          :src="customImageSrc"
          :alt="`${proc.name} icon`"
          class="w-10 h-10 object-contain"
          @error="imgFailed = true"
        />
        <component v-else :is="serviceIconConfig.icon" class="w-9 h-9" />
        </a>

      </div>

      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-2">
          <span class="w-2 h-2 rounded-full shrink-0" :class="statusDotClass(proc.status)" />
          <h2 class="font-semibold text-sm text-slate-900 dark:text-white truncate">{{ proc.name }}</h2>
          <span class="text-[10px] font-mono px-1.5 py-0.2 rounded bg-slate-100 dark:bg-slate-800/90 text-slate-600 dark:text-slate-400 border border-slate-200 dark:border-slate-700/60 shrink-0">
            #{{ proc.pm_id }}
          </span>
          <span
            class="text-[10px] font-medium px-2 py-0.5 rounded-full border shrink-0 hidden md:inline-block"
            :class="statusPillClasses(proc.status)"
          >
            {{ proc.status }}
          </span>
        </div>
        <p class="text-xs font-mono text-slate-500 dark:text-slate-400 mt-0.5 truncate">
          {{ proc.type }} · PID {{ proc.pid ?? "—" }}
        </p>
      </div>
    </div>

    <!-- Center: Inline Metrics -->
    <div class="flex items-center gap-4 sm:gap-6 font-mono text-xs text-slate-500 dark:text-slate-400 px-2 shrink-0">
      <div>CPU <span class="text-slate-800 dark:text-slate-200 font-semibold ml-1">{{ proc.cpu }}</span></div>
      <div>RAM <span class="text-sky-600 dark:text-sky-300 font-semibold ml-1">{{ proc.memory }}</span></div>
      <div>Restarts <span class="text-slate-800 dark:text-slate-200 font-semibold ml-1">{{ proc.restarts }}</span></div>
    </div>

    <!-- Right: Action Buttons -->
    <div class="flex items-center gap-1.5 shrink-0 justify-end">
      <button
        @click="$emit('action', 'start', proc.name)"
        class="inline-flex items-center justify-center p-2 rounded-xl text-xs font-medium bg-emerald-500/10 hover:bg-emerald-500/20 text-emerald-600 dark:text-emerald-300 border border-emerald-500/25 transition cursor-pointer"
        title="Start Process"
      >
        <Play class="w-3.5 h-3.5" />
      </button>

  <div class="inline-flex items-stretch rounded-xl overflow-hidden border border-amber-500/25">
  <button
    @click="$emit('action', 'restart', proc.name, { killLingering: killLingeringOnRestart })"
    class="inline-flex items-center justify-center p-2 text-xs font-medium bg-sky-500/10 hover:bg-sky-500/20 text-sky-600 dark:text-sky-300 transition cursor-pointer"
    :title="killLingeringOnRestart ? `Restart ${proc.name} (pkill lingering ON)` : `Restart ${proc.name}`"
  >
    <RotateCw class="w-3.5 h-3.5" />
  </button>

  <button
    type="button"
    @click.stop="killLingeringOnRestart = !killLingeringOnRestart"
    class="px-1.5 py-2 text-[10px] font-mono border-l border-sky-500/25 inline-flex items-center justify-center transition cursor-pointer"
    :class="
      killLingeringOnRestart
        ? 'bg-rose-500/25 text-rose-300'
        : 'bg-slate-500/10 text-slate-400 hover:text-rose-300'
    "
    :title="killLingeringOnRestart ? 'pkill lingering enabled for restart' : 'Enable pkill lingering on restart'"
  >
    <Skull class="w-3 h-3" />
  </button>
  </div>

  <div class="inline-flex items-stretch rounded-xl overflow-hidden border border-amber-500/25">
  <button
    @click="$emit('action', 'stop', proc.name, { killLingering: killLingeringOnStop })"
    class="inline-flex items-center justify-center p-2 text-xs font-medium bg-amber-500/10 hover:bg-amber-500/20 text-amber-600 dark:text-amber-300 transition cursor-pointer"
    :title="killLingeringOnStop ? `Stop ${proc.name} (pkill lingering ON)` : `Stop ${proc.name}`"
  >
    <Square class="w-3.5 h-3.5" />
  </button>
  <button
    type="button"
    @click.stop="killLingeringOnStop = !killLingeringOnStop"
    class="px-1.5 py-2 text-[10px] font-mono border-l border-amber-500/25 inline-flex items-center justify-center transition cursor-pointer"
    :class="
      killLingeringOnStop
        ? 'bg-rose-500/25 text-rose-300'
        : 'bg-slate-500/10 text-slate-400 hover:text-rose-300'
    "
    :title="killLingeringOnStop ? 'pkill lingering enabled for stop' : 'Enable pkill lingering on stop'"
  >
    <Skull class="w-3 h-3" />
  </button>
</div>

      <a
        v-if="serviceUrl"
        :href="serviceUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="inline-flex items-center justify-center gap-1 p-2 rounded-xl text-xs font-medium bg-violet-500/15 hover:bg-violet-500/25 text-violet-700 dark:text-violet-200 border border-violet-500/35 transition"
        :title="`Open ${proc.name} (${serviceUrl})`"
      >
        <ExternalLink class="w-3.5 h-3.5 shrink-0" />
        <span class="font-mono text-xs">:{{ proc.port }}</span>
      </a>
      <button
        v-else
        @click="$emit('import', proc.name)"
        class="inline-flex items-center justify-center p-2 rounded-xl text-xs font-medium bg-violet-500/10 hover:bg-violet-500/20 text-violet-600 dark:text-violet-300 border border-violet-500/25 transition cursor-pointer"
        title="Add/update this service in ecosystem.config.js"
      >
        <FileCode class="w-3.5 h-3.5" />
      </button>
<button
  @click="$emit('viewLogs', proc.name)"
  class="inline-flex items-center justify-center py-2 px-2 rounded-xl text-xs font-medium bg-indigo-500/10 hover:bg-indigo-500/20 text-indigo-600 dark:text-indigo-300 border border-indigo-500/25 transition cursor-pointer"
  :title="`View ${proc.name} logs`"
>
  <ScrollText class="w-3.5 h-3.5 shrink-0" />
</button>
      <button
        @click="$emit('action', 'delete', proc.name)"
        class="inline-flex items-center justify-center p-2 rounded-xl text-xs font-medium bg-rose-500/10 hover:bg-rose-500/20 text-rose-600 dark:text-rose-300 border border-rose-500/25 transition cursor-pointer"
        title="Delete Process"
      >
        <Trash2 class="w-3.5 h-3.5" />
      </button>

    </div>
  </article>
</template>