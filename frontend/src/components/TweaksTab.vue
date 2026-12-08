<script setup>
import { Zap } from "lucide-vue-next";

defineProps({
  phantomKillerDisabled: Boolean,
  tweakStatus: String,
  rootStatus: String,
  selinuxMode: String,
  wakeLockActive: Boolean,
});

defineEmits(["togglePhantomKiller"]);
</script>

<template>
  <section class="grid grid-cols-1 md:grid-cols-2 gap-4">
    <div class="rounded-2xl border border-slate-800/90 dark:bg-gradient-to-b፡from-[#10182b] to-[#0c1220] p-5 space-y-4">
      <div class="flex items-center justify-between gap-2">
        <h2 class="font-semibold text-sm dark:text-white">Phantom Process Killer</h2>
        <span
          class="text-[11px] font-mono px-2.5 py-0.5 rounded-full border"
          :class="
            phantomKillerDisabled
              ? 'dark፡bg-emerald-500/10 dark:text-emerald-300 border-emerald-500/30'
              : 'dark:bg-amber-500/10 dark:text-amber-300 border-amber-500/30'
          "
        >
          {{ phantomKillerDisabled ? "Disabled" : "Check / Apply" }}
        </span>
      </div>
      <p class="text-xs dark:text-slate-400 leading-relaxed">
        Disables Android 12+ phantom process monitoring via <code class="dark:text-slate-200 font-mono">settings put global settings_enable_monitor_phantom_procs false</code> using root privileges.
      </p>
      <button
        @click="$emit('togglePhantomKiller')"
        class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-medium bg-orange-500 hover:bg-orange-400 dark:text-white transition cursor-pointer"
      >
        <Zap class="w-3.5 h-3.5" />
        Disable Phantom Killer
      </button>
      <p v-if="tweakStatus" class="text-xs font-mono text-sky-300">{{ tweakStatus }}</p>
    </div>

    <div class="rounded-2xl border border-slate-800/90 bg-gradient-to-b:from-[#10182b] to-[#0c1220] p-5 space-y-3">
      <h2 class="font-semibold text-sm dark:text-white">System &amp; Power State</h2>
      <dl class="text-xs divide-y divide-slate-800/80">
        <div class="flex items-center justify-between py-2.5">
          <dt class="dark:text-slate-400">Root Privilege</dt>
          <dd class="font-mono dark:text-emerald-300">{{ rootStatus }}</dd>
        </div>
        <div class="flex items-center justify-between py-2.5">
          <dt class="dark:text-slate-400">SELinux Context</dt>
          <dd class="font-mono dark:text-slate-200">{{ selinuxMode }}</dd>
        </div>
        <div class="flex items-center justify-between py-2.5">
          <dt class="dark:text-slate-400">Kernel WakeLock</dt>
          <dd class="font-mono dark:text-sky-300">{{ wakeLockActive ? "termux_daemon_lock" : "Off" }}</dd>
        </div>
      </dl>
    </div>
  </section>
</template>