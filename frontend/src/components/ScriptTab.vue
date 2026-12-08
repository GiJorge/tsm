<script setup>

defineProps({
  bootScriptContent: String,
});

defineEmits(["update:bootScriptContent"]);
</script>

<template>
  <section class="rounded-2xl border border-slate-800/90 bg-gradient-to-b:from-[#10182b] to-[#0c1220] p-5 space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <h2 class="font-semibold text-sm dark:text-white">Magisk / KernelSU Boot Script</h2>
        <p class="text-xs font-mono dark:text-slate-400 mt-0.5">/data/adb/service.d/termux_service_manager.sh</p>
      </div>
      <span class="text-[11px] font-mono px-2.5 py-1 rounded-lg dark:bg-slate-800 dark:text-slate-300 border border-slate-700">
        chmod +x
      </span>
    </div>

    <textarea
      :value="bootScriptContent"
      @input="$emit('update:bootScriptContent', $event.target.value)"
      rows="17"
      class="w-full rounded-xl dark:bg-[#070b12] border border-slate-800 p-3.5 font-mono text-xs dark:text-slate-200 leading-relaxed focus:outline-none focus:border-orange-500"
    ></textarea>
  </section>
</template>