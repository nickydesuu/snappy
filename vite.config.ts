import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

// Config pensada para Tauri: puerto fijo y sin limpiar la consola
// (así se ven los errores de Rust y de Vite a la vez).
export default defineConfig({
  plugins: [solid()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    // WebView2 es Chromium moderno: no hace falta transpilar para navegadores viejos.
    target: "chrome120",
    minify: "esbuild",
    cssMinify: true,
  },
});
