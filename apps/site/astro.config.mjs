import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://leonardobetti.github.io",
  base: "/PeltaComicReader",
  output: "static",
  vite: {
    plugins: [tailwindcss()],
  },
});
