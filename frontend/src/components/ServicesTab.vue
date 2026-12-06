<script setup>



import { FileCode } from "lucide-vue-next";
import ServiceCard from "./ServiceCard.vue";

defineProps({
  processes: Array,
  viewMode: {
    type: String,
    default: "grid"
  }
});

defineEmits(["action", "import", "openEcosystem", "viewLogs"]);

</script>
<template>
  <section>
    <div
      v-if="processes.length === 0"
      class="rounded-2xl border border-dashed border-slate-300 dark:border-slate-800 bg-white/70 dark:bg-[#0d1322]/60 p-10 text-center space-y-3"
    >
      <p class="text-sm font-medium text-slate-700 dark:text-slate-300">No PM2 processes running</p>
      <p class="text-xs text-slate-500 max-w-md mx-auto">
        Edit <code class="text-orange-500 dark:text-orange-400">ecosystem.config.js</code> to add or update services and apply them to PM2.
      </p>
      <button
        @click="$emit('openEcosystem')"
        class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-medium bg-orange-500 hover:bg-orange-400 text-white transition cursor-pointer"
      >
        <FileCode class="w-3.5 h-3.5" />
        Open ecosystem.config.js
      </button>
    </div>

    <div
      v-else
      :class="
        viewMode === 'grid'
          ? 'grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4'
          : 'flex flex-col gap-2.5'
      "
    >
      <ServiceCard
v-for="proc in processes"
  :key="proc.id || proc.name"
  :proc="proc"
  :viewMode="viewMode"
  @action="(act, name) => $emit('action', act, name)"
  @import="(name) => $emit('import', name)"
  @viewLogs="(name) => $emit('viewLogs', name)"
      />
    </div>
  </section>
</template>