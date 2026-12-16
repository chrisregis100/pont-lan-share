import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { faqPageJsonLd } from "./src/faq.ts";

function faqJsonLd(): Plugin {
  const script = `<script type="application/ld+json">${faqPageJsonLd()}</script>`;
  return {
    name: "faq-jsonld",
    transformIndexHtml(html) {
      return html.replace("</head>", `    ${script}\n  </head>`);
    },
  };
}

export default defineConfig({
  // Pas de repli SPA : un installateur absent doit répondre 404, pas la page HTML.
  appType: "mpa",
  plugins: [react(), faqJsonLd()],
});
