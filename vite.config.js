import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import { paraglideVitePlugin } from "@inlang/paraglide-js";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const devHost = process.env.TAURI_DEV_HOST;
const repoRoot = fileURLToPath(new URL(".", import.meta.url));
const packageVersion = JSON.parse(
  readFileSync(new URL("./package.json", import.meta.url), "utf8"),
).version;

// ! The demo shows the latest published release, not this branch's own `package.json` (the
// release workflow writes the real version only into the tagged commit, never merged back):
// read it from the repo's own tags instead of a hand-copied number.
const latestReleaseVersion = () => {
  try {
    execFileSync("git", ["fetch", "--tags", "--quiet"], { cwd: repoRoot, stdio: "ignore" });
  } catch {
    // Offline or no remote: fall through to whatever tags are already local.
  }

  try {
    const latest = execFileSync("git", ["tag", "--list", "v*", "--sort=-v:refname"], {
      cwd: repoRoot,
      encoding: "utf8",
    })
      .split("\n")
      .map((line) => line.trim())
      .find(Boolean);

    return latest ? latest.replace(/^v/, "") : packageVersion;
  } catch {
    return packageVersion;
  }
};

const offlineTexts = () => ({
  name: "offline-texts",
  generateBundle() {
    const dir = fileURLToPath(new URL("./messages", import.meta.url));
    const texts = Object.fromEntries(
      readdirSync(dir)
        .filter((file) => file.endsWith(".json"))
        .map((file) => {
          const messages = JSON.parse(readFileSync(`${dir}/${file}`, "utf8"));

          return [
            file.slice(0, -".json".length),
            [messages.offline_title, messages.offline_text, messages.offline_retry],
          ];
        }),
    );

    this.emitFile({
      type: "asset",
      fileName: "offline-texts.js",
      source: `self.OFFLINE_TEXTS = ${JSON.stringify(texts)};\n`,
    });
  },
});

// ! `manifest.webmanifest` is a static `public/` file, copied as-is: its own absolute paths
// (`icons[].src`, `start_url`, `scope`, `id`) need the base path too, fixed up after the copy.
const fixManifestBase = (base) => ({
  name: "fix-manifest-base",
  apply: "build",
  closeBundle() {
    if (base === "/") {
      return;
    }

    const path = fileURLToPath(new URL("./ui/dist/manifest.webmanifest", import.meta.url));
    const manifest = JSON.parse(readFileSync(path, "utf8"));
    const withBase = (value) => (value.startsWith("/") ? `${base}${value.slice(1)}` : value);

    manifest.id = withBase(manifest.id);
    manifest.start_url = withBase(manifest.start_url);
    manifest.scope = withBase(manifest.scope);
    manifest.icons = manifest.icons.map((icon) => ({ ...icon, src: withBase(icon.src) }));
    writeFileSync(path, JSON.stringify(manifest));
  },
});

export default defineConfig(({ mode }) => ({
  root: "ui",
  // ! `npm run build:demo` only (`vite build --mode demo`, `ui/.env.demo`): the public demo is
  // served by drops-web under this sub-path; every other mode keeps the app at the domain root.
  base: mode === "demo" ? "/twitch-miner/demo/" : "/",
  define: {
    __APP_VERSION__: JSON.stringify(mode === "demo" ? latestReleaseVersion() : packageVersion),
  },
  plugins: [
    paraglideVitePlugin({
      project: fileURLToPath(new URL("./project.inlang", import.meta.url)),
      outdir: fileURLToPath(new URL("./ui/src/lib/paraglide", import.meta.url)),
      strategy: ["globalVariable", "baseLocale"],
      outputStructure: "locale-modules",
      emitTsDeclarations: true,
    }),
    tailwindcss(),
    svelte(),
    offlineTexts(),
    fixManifestBase(mode === "demo" ? "/twitch-miner/demo/" : "/"),
  ],
  resolve: {
    alias: {
      $lib: fileURLToPath(new URL("./ui/src/lib", import.meta.url)),
      // ! Swapped at the module-resolution level, not behind a runtime check: the real demo
      // backend (fixtures, live-API mapping) and banner then never enter the normal or Tauri
      // build's module graph at all, guaranteed regardless of what the minifier can prove dead.
      "$demo-runtime": fileURLToPath(
        new URL(
          mode === "demo" ? "./ui/src/lib/demo/demo-backend.ts" : "./ui/src/lib/demo/demo-noop.ts",
          import.meta.url,
        ),
      ),
      "$demo-banner": fileURLToPath(
        new URL(
          mode === "demo"
            ? "./ui/src/components/layout/DemoBanner.svelte"
            : "./ui/src/components/layout/NoopBanner.svelte",
          import.meta.url,
        ),
      ),
    },
  },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: devHost || false,
    hmr: devHost ? { protocol: "ws", host: devHost, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
    proxy: {
      "/api": { target: process.env.MINER_PROXY ?? "http://127.0.0.1:8080", ws: true },
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    outDir: "dist",
    chunkSizeWarningLimit: 1000,
    emptyOutDir: true,
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari16.4",
    minify: !process.env.TAURI_ENV_DEBUG,
    sourcemap: Boolean(process.env.TAURI_ENV_DEBUG),
    // ! A small font would become a `data:` URI, which `font-src 'self'` in the app's CSP refuses.
    assetsInlineLimit: (filePath) => (filePath.endsWith(".woff2") ? false : undefined),
  },
}));
