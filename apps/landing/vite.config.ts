import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  // Pas de repli SPA : un installateur absent doit répondre 404, pas la page HTML.
  appType: "mpa",
  plugins: [react(), tailwindcss()],
});
