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
  Music,
  ShieldCheck,
  Database,
  Globe,
  Terminal,
  Box,
} from "lucide-vue-next";

const props = defineProps({
  proc: Object,
});

const imgFailed = ref(false);


watch(
  () => props.proc?.icon,
  () => {
    imgFailed.value = false;
  }
);

defineEmits(["action", "import"]);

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

const customImageSrc = computed(() => {
  const raw = String(props.proc?.icon || "").trim();
  if (!raw) return null;
  if (raw.startsWith("http://") || raw.startsWith("https://")) {
    return raw;
  }
  if (raw.startsWith("/api/icons/")) {
    return raw;
  }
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
    return {
      icon: BookOpen,
      classes: "bg-amber-500/15 text-amber-300 border-amber-500/30",
    };
  }
  if (name.includes("jellyfin") || name.includes("plex") || name.includes("media") || name.includes("video")) {
    return {
      icon: Film,
      classes: "bg-fuchsia-500/15 text-fuchsia-300 border-fuchsia-500/30",
    };
  }
  if (name.includes("navidrome") || name.includes("music") || name.includes("audio") || name.includes("meditat")) {
    return {
      icon: Music,
      classes: "bg-pink-500/15 text-pink-300 border-pink-500/30",
    };
  }
  if (name.includes("caddy") || name.includes("proxy") || name.includes("nginx") || name.includes("tunnel")) {
    return {
      icon: Globe,
      classes: "bg-sky-500/15 text-sky-300 border-sky-500/30",
    };
  }
  if (name.includes("pocket") || name.includes("auth") || name.includes("id") || name.includes("tailscale")) {
    return {
      icon: ShieldCheck,
      classes: "bg-emerald-500/15 text-emerald-300 border-emerald-500/30",
    };
  }
  if (name.includes("backup") || name.includes("db") || name.includes("sql") || name.includes("sync")) {
    return {
      icon: Database,
      classes: "bg-violet-500/15 text-violet-300 border-violet-500/30",
    };
  }
  if (name.includes("tsm") || name.includes("manager") || name.includes("wismed") || name.includes("memos")) {
    return {
      icon: Terminal,
      classes: "bg-orange-500/15 text-orange-300 border-orange-500/30",
    };
  }

  return {
    icon: Box,
    classes: "bg-slate-800/90 text-slate-300 border-slate-700/70",
  };
});

</script>



<template>
 <article class="group rounded-2xl border border-slate-800/90 bg-gradient-to-b from-[#10182b] to-[#0c1220] p-4 hover:border-slate-700 transition flex flex-col justify-between gap-4 shadow-lg shadow-black/20">
    <div class="space-y-3.5">
      <div class="flex items-start justify-between gap-3">
        <div class="flex items-start gap-3 min-w-0">
  <div
  class="h-14 w-14 rounded-xl border flex items-center justify-center shrink-0 overflow-hidden"
  :class="serviceIconConfig.classes"
>
  <img
    v-if="customImageSrc && !imgFailed"
    :src="customImageSrc"
    :alt="`${proc.name} icon`"
    class="w-10 h-10 object-contain"
    @error="imgFailed = true"
  />
  <component v-else :is="serviceIconConfig.icon" class="w-4 h-4" />
</div>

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