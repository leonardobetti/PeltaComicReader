import { copyFileSync, existsSync, mkdirSync } from "node:fs"
import { dirname, resolve } from "node:path"
import { fileURLToPath } from "node:url"
import { defineConfig } from "vite"

export default defineConfig({
  base: "./",
  server: {
    port: 3000,
    open: true,
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
  optimizeDeps: {
    exclude: ["libarchive.js"],
  },
  plugins: [
    {
      name: "copy-libarchive-files",
      writeBundle() {
        try {
          const __dirname = dirname(fileURLToPath(import.meta.url))
          const libarchivePath = resolve(__dirname, "node_modules/libarchive.js/dist")
          const distPath = resolve(__dirname, "dist/vendor/libarchive")

          if (!existsSync(libarchivePath)) {
            console.warn("libarchive.js dist folder not found")
            return
          }

          mkdirSync(resolve(distPath, "wasm-gen"), { recursive: true })
          copyFileSync(`${libarchivePath}/worker-bundle.js`, `${distPath}/worker-bundle.js`)

          const wasmPath = `${libarchivePath}/wasm-gen/libarchive.wasm`
          if (existsSync(wasmPath)) {
            copyFileSync(wasmPath, `${distPath}/wasm-gen/libarchive.wasm`)
          }
        } catch (err) {
          console.warn("Could not copy libarchive.js files:", err)
        }
      },
    },
  ],
})
