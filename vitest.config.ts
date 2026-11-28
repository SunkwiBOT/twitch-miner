import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [
    svelte({ configFile: fileURLToPath(new URL("./ui/svelte.config.js", import.meta.url)) }),
  ],
  resolve: {
    alias: {
      $lib: fileURLToPath(new URL("./ui/src/lib", import.meta.url)),
    },
    conditions: ["browser"],
  },
  test: {
    environment: "jsdom",
    include: ["ui/src/**/*.test.ts"],
  },
});
