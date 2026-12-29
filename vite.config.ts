import { defineConfig } from "vite-plus";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  fmt: {
    ignorePatterns: ["src-tauri/gen/**"],
  },
  lint: {
    ignorePatterns: ["src-tauri/gen/**"],
  },
  server: {
    port: 4589,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
