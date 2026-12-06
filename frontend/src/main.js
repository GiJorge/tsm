

import { createApp } from "vue";
import App from "./App.vue";
import "./style.css"; // or your main CSS file
import { registerSW } from "virtual:pwa-register";

registerSW({ immediate: true });

createApp(App).mount("#app");