<script setup>
import { CheckCircle2, AlertCircle, AlertTriangle, Info, X } from "lucide-vue-next";

defineProps({
  toasts: Array,
});

defineEmits(["remove"]);

function toastClasses(type) {
  if (type === "success") return "bg-emerald-950/90 border-emerald-500/40 text-emerald-200 shadow-emerald-950/50";
  if (type === "error") return "bg-rose-950/90 border-rose-500/40 text-rose-200 shadow-rose-950/50";
  if (type === "warning") return "bg-amber-950/90 border-amber-500/40 text-amber-200 shadow-amber-950/50";
  return "bg-slate-900/90 border-slate-700 text-slate-200 shadow-black/50";
}

function iconComponent(type) {
  if (type === "success") return CheckCircle2;
  if (type === "error") return AlertCircle;
  if (type === "warning") return AlertTriangle;
  return Info;
}

function iconColor(type) {
  if (type === "success") return "text-emerald-400";
  if (type === "error") return "text-rose-400";
  if (type === "warning") return "text-amber-400";
  return "text-sky-400";
}
</script>

<template>
  <div class="fixed bottom-5 right-5 z-50 flex flex-col gap-2 max-w-sm w-full pointer-events-none px-4 sm:px-0">
    <TransitionGroup
      enter-active-class="transition duration-300 ease-out"
      enter-from-class="transform translate-y-4 opacity-0 scale-95"
      enter-to-class="transform translate-y-0 opacity-100 scale-100"
      leave-active-class="transition duration-200 ease-in"
      leave-from-class="transform translate-y-0 opacity-100 scale-100"
      leave-to-class="transform translate-y-2 opacity-0 scale-95"
    >
      <div
        v-for="toast in toasts"
        :key="toast.id"
        class="pointer-events-auto flex items-start gap-3 p-3.5 rounded-2xl border backdrop-blur-md shadow-xl transition"
        :class="toastClasses(toast.type)"
      >
        <component
          :is="iconComponent(toast.type)"
          class="w-4 h-4 shrink-0 mt-0.5"
          :class="iconColor(toast.type)"
        />
        <div class="flex-1 text-xs leading-relaxed font-medium">
          <p class="font-semibold text-white mb-0.5" v-if="toast.title">{{ toast.title }}</p>
          <p class="font-mono text-[11px] opacity-90 break-words">{{ toast.message }}</p>
        </div>
        <button
          @click="$emit('remove', toast.id)"
          class="text-slate-400 hover:text-slate-200 transition cursor-pointer -mr-1 -mt-1 p-1"
        >
          <X class="w-3.5 h-3.5" />
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>