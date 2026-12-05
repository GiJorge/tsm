<script setup>
import { FileCode, Upload } from "lucide-vue-next";

defineProps({
  ecosystemPath: String,
  ecosystemContent: String,
  ecosystemStatus: String,
  applyingEcosystem: Boolean,
});

defineEmits([
  "update:ecosystemPath",
  "update:ecosystemContent",
  "loadTemplate",
  "reloadFile",
  "applyConfig",
]);
</script>

<template>
  <section class="rounded-2xl border border-slate-800/90 bg-gradient-to-b from-[#10182b] to-[#0c1220] p-5 space-y-4">
    <div class="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
      <div>
        <h2 class="font-semibold text-sm sm:text-base text-white">PM2 Ecosystem Config Editor</h2>
        <p class="text-xs text-slate-400 mt-0.5">
          Edit <code class="text-orange-300">module.exports = { apps: [...] }</code> directly, then apply &amp; save to PM2.
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          @click="$emit('loadTemplate')"
          class="inline-flex items-center gap-1.5 px-3 py-2 rounded-xl text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 transition cursor-pointer"
        >
          Load wismed Template
        </button>

        <button
          type="button"
          @click="$emit('reloadFile')"
          class="inline-flex items-center gap-1.5 px-3 py-2 rounded-xl text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 transition cursor-pointer"
        >
          Reload File
        </button>

        <button
          type="button"
          @click="$emit('applyConfig')"
          :disabled="applyingEcosystem"
          class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-medium bg-emerald-600 hover:bg-emerald-500 disabled:opacity-50 text-white transition cursor-pointer"
        >
          <Upload class="w-3.5 h-3.5" />
          {{ applyingEcosystem ? "Applying..." : "Save & Apply to PM2" }}
        </button>
      </div>
    </div>

    <div>
      <label class="block text-xs font-mono text-slate-400 mb-1.5">Config File Path</label>
      <input
        :value="ecosystemPath"
        @input="$emit('update:ecosystemPath', $event.target.value)"
        type="text"
        class="w-full rounded-xl bg-[#070b12] border border-slate-800 px-3.5 py-2 font-mono text-xs text-slate-200 focus:outline-none focus:border-orange-500"
      />
    </div>

    <textarea
      :value="ecosystemContent"
      @input="$emit('update:ecosystemContent', $event.target.value)"
      rows="20"
      spellcheck="false"
      class="w-full rounded-xl bg-[#070b12] border border-slate-800 p-4 font-mono text-xs text-emerald-300 leading-relaxed focus:outline-none focus:border-orange-500"
    ></textarea>

    <div
      v-if="ecosystemStatus"
      class="px-3.5 py-2.5 rounded-xl bg-slate-950/90 border border-slate-800 text-xs font-mono text-sky-300 whitespace-pre-wrap"
    >
      {{ ecosystemStatus }}
    </div>
  </section>
</template>