import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig(({ mode }) => ({
  plugins: [react()],
  // The desktop global reset changes native control metrics and typography.
  resolve: mode === "android-v15-full" ? {
    alias: { "./styles.css": "./android-v15-full/v15/phone.css" },
  } : undefined,
  define: {
    "import.meta.env.VITE_LIFE_OS_FULL": JSON.stringify(mode === "android-v15-full" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_A": JSON.stringify(mode === "android-v15-understanding-a" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M2C": JSON.stringify(mode === "android-m2c" || mode === "android-pilot" || mode === "android-pilot-online" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_PILOT": JSON.stringify(mode === "android-pilot" || mode === "android-pilot-online" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_PILOT_ONLINE": JSON.stringify(mode === "android-pilot-online" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M2C_DEBUG_HOOKS": JSON.stringify(mode === "android-m2c" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M2B": JSON.stringify(mode === "android-m2b" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M2B_DEBUG_HOOKS": JSON.stringify(mode === "android-m2b" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_FEASIBILITY_M0": JSON.stringify(mode === "android-m0" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M1": JSON.stringify(mode === "android-m1" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M1_DEBUG_HOOKS": JSON.stringify(mode === "android-m1" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M2A": JSON.stringify(mode === "android-m2a" ? "1" : "0"),
    "import.meta.env.VITE_LIFE_OS_ANDROID_M2A_DEBUG_HOOKS": JSON.stringify(mode === "android-m2a" ? "1" : "0"),
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/.tools/**", "**/src-tauri/target/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    target: "es2020",
    minify: !process.env.TAURI_DEBUG ? "esbuild" : false,
    sourcemap: !!process.env.TAURI_DEBUG,
  },
}));
