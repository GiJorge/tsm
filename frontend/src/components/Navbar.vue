<script setup>
import {
  Activity,
  Cpu,
  HardDrive,
  Shield,
  Terminal,
  FileCode,
  GlobeLock,
  Zap,
  Wifi,
  WifiOff,
  Server,
   Sun, Moon, LayoutGrid, List,
  RefreshCw,
  Save,
  BatteryMedium,
} from "lucide-vue-next";


defineProps({
  isDarkMode: Boolean,
  viewMode: String,
  activeTab: String,
  processesCount: Number,
  runningCount: Number,
  apiBase: String,
  cpuLoad: String,
  ramUsage: String,
  batteryState: { type: String, default: "N/A" },
  rootStatus: String,
  phantomKillerDisabled: Boolean,
  wsConnected: Boolean,
  loading: Boolean,
  tailscaleUp: Boolean,
});

defineEmits(["update:activeTab", "refresh", "toggleTheme", "setViewMode","save"]);
</script>

<template>
  <header class=" top-0 z-20 border-b border-slate-800/80 bg-[#0d1322]/85 backdrop-blur-md">
    <div class="max-w-7xl mx-auto px-4 py-3 flex flex-col gap-3 xl:flex-row xl:items-center xl:justify-between">
      <div class="flex items-center gap-3">
        <div class="h-10 w-10 rounded-xl bg-gradient-to-br:from-orange-500/20 to-amber-500/10 border border-orange-500/30 flex items-center justify-center text-orange-400 shrink-0">
          <Server class="w-5 h-5" />
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <h1 class=" sm:text-lg font-semibold tracking-tight text-white">
            PM2 Services Manager
            </h1>
            <span class="text-[12px] font-mono px-2 py-0.5 rounded-full bg-orange-500/10 text-orange-300 border border-orange-500/25">
              {{ runningCount }}/{{ processesCount }} online
            </span>
          </div>
          <p class="text-xs font-mono text-slate-400 truncate">
            {{ apiBase }}
          </p>
        </div>
      </div>

      <!-- Telemetry Strip -->
      <div class="flex flex-wrap items-center gap-1.5 text-xs">
        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-slate-900/90 border border-slate-800">
          <Cpu class="w-3.5 h-3.5 text-sky-400 shrink-0" />
          <span class="text-slate-400">CPU</span>
          <span class="font-mono font-medium text-slate-200">{{ cpuLoad }}</span>
        </div>

        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-slate-900/90 border border-slate-800">
          <HardDrive class="w-3.5 h-3.5 text-violet-400 shrink-0" />
          <span class="text-slate-400">RAM</span>
          <span class="font-mono font-medium text-slate-200">{{ ramUsage }}</span>
        </div>
           <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-slate-900/90 border border-slate-800">
          <BatteryMedium class="w-3.5 h-3.5 text-yellow-400 shrink-0" />
        
          <span class="font-mono font-medium text-slate-200">{{ batteryState }}</span>
        </div>
       
        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-slate-900/90 border border-slate-800">
          <Shield class="w-3.5 h-3.5 text-emerald-400 shrink-0" />
          <span class="font-mono text-emerald-300">{{ rootStatus }}</span>
        </div>
<div
  class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border"
  :class="
    tailscaleUp
      ? 'bg-emerald-500/10 border-emerald-500/25 text-emerald-300'
      : 'bg-amber-500/10 border-amber-500/25 text-amber-300'
  "
>

  <GlobeLock
    class="w-3.5 h-3.5 shrink-0"
    :class="tailscaleUp ? 'text-emerald-400' : 'text-amber-400'"
  />
  <span class="text-slate-400">TS:</span>
  <span class="font-mono font-medium">{{ tailscaleUp ? "Up" : "Down" }}</span>
</div>
        <button
          @click="$emit('update:activeTab', 'tweaks')"
          class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-slate-900/90 hover:bg-slate-800 border border-slate-800 transition cursor-pointer"
        >
          <Zap class="w-3.5 h-3.5 text-amber-400 shrink-0" />
          <span class="text-slate-400">PPK:</span>
          <span
            class="font-mono font-medium"
            :class="phantomKillerDisabled ? 'text-emerald-400' : 'text-amber-300'"
          >
            {{ phantomKillerDisabled ? "Off" : "Check" }}
          </span>
        </button>

        <div
          class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border"
          :class="
            wsConnected
              ? 'bg-emerald-500/10 border-emerald-500/25 text-emerald-300'
              : 'bg-rose-500/10 border-rose-500/25 text-rose-300'
          "
        >
          <component :is="wsConnected ? Wifi : WifiOff" class="w-3.5 h-3.5 shrink-0" />
          <span class="font-mono font-medium">{{ wsConnected ? "WS Live" : "WS Off" }}</span>
        </div>
      </div>
    </div>

    <!-- Sub-bar: Navigation Tabs -->
    <div class="border-t border-slate-800/60 bg-[#0b101b]/80">
      <div class="max-w-7xl mx-auto px-4 py-2 flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-1 overflow-x-auto pb-0.5 sm:pb-0">
          <button
            v-for="tab in [
              { id: 'processes', label: 'Services', icon: Activity },
              { id: 'ecosystem', label: 'ecosystem.config.js', icon: FileCode },
              { id: 'logs', label: 'Live Logs', icon: Terminal },
              { id: 'tweaks', label: 'Android Tweaks', icon: Shield },
              { id: 'script', label: 'service.d', icon: FileCode },
            ]"
            :key="tab.id"
            @click="$emit('update:activeTab', tab.id)"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer whitespace-nowrap"
            :class="
              activeTab === tab.id
                ? 'bg-orange-500 text-white shadow-sm shadow-orange-500/25'
                : 'text-slate-400 hover:text-slate-200 hover:bg-slate-800/70'
            "
          >
            <component :is="tab.icon" class="w-3.5 h-3.5" />
            {{ tab.label }}
          </button>
        </div>

     <div class="flex items-center gap-1.5 bg-slate-900/60 dark:bg-slate-900/90 border border-slate-700/50 p-1 rounded-xl">
      <!-- View Switcher -->
    <button
      @click="$emit('setViewMode', 'grid')"
      :class="viewMode === 'grid' ? 'bg-orange-500/20 text-orange-400 border-orange-500/30' : 'text-slate-400 hover:text-slate-200'"
      class="p-1.5 rounded-lg border border-transparent transition cursor-pointer"
      title="Grid View"
    >
      <LayoutGrid class="w-4 h-4" />
    </button>
    <button
      @click="$emit('setViewMode', 'list')"
      :class="viewMode === 'list' ? 'bg-orange-500/20 text-orange-400 border-orange-500/30' : 'text-slate-400 hover:text-slate-200'"
      class="p-1.5 rounded-lg border border-transparent transition cursor-pointer"
      title="List View"
    >
      <List class="w-4 h-4" />
    </button>

    <div class="w-px h-4 bg-slate-700/60 mx-0.5"></div>

    <!-- Theme Toggle -->
    <button
      @click="$emit('toggleTheme')"
      class="p-1.5 rounded-lg text-slate-400 hover:text-slate-200 border border-transparent transition cursor-pointer"
      :title="isDarkMode ? 'Switch to Light Mode' : 'Switch to Dark Mode'"
    >
      <Sun v-if="isDarkMode" class="w-4 h-4 text-amber-400" />
      <Moon v-else class="w-4 h-4 text-indigo-400" />
    </button>    
      <button
            @click="$emit('refresh')"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-slate-800/90 hover:bg-slate-700/90 text-slate-200 border border-slate-700/80 transition cursor-pointer"
          >
            <RefreshCw class="w-3.5 h-3.5" :class="{ 'animate-spin': loading }" />
            Refresh
          </button>

          <button
            @click="$emit('save')"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-emerald-600 hover:bg-emerald-500 text-white shadow-sm shadow-emerald-600/20 transition cursor-pointer"
          >
            <Save class="w-3.5 h-3.5" />
            PM2 Save
          </button>
        </div>
      </div>
    </div>
  </header>
</template>