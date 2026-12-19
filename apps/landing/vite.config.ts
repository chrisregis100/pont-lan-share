import { readFileSync } from "node:fs";
import { dirname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig, type Connect, type Plugin } from "vite";
import { faqPageJsonLd } from "./src/faq.ts";
import { renderLegalMarkdown, renderLegalPageBody, requiredLegalSentences } from "./src/legal-html.ts";

const root = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(root, "../..");

const legalEntries = [
  {
    suffix: `${sep}code-signing-policy${sep}index.html`,
    markdown: "CODE_SIGNING_POLICY.md",
  },
  {
    suffix: `${sep}privacy${sep}index.html`,
    markdown: "PRIVACY.md",
  },
] as const;

const legalRoutes: Record<string, string> = {
  "/code-signing-policy": "/code-signing-policy/index.html",
  "/code-signing-policy/": "/code-signing-policy/index.html",
  "/privacy": "/privacy/index.html",
  "/privacy/": "/privacy/index.html",
};

function faqJsonLd(): Plugin {
  const script = `<script type="application/ld+json">${faqPageJsonLd()}</script>`;
  return {
    name: "faq-jsonld",
    transformIndexHtml(html, ctx) {
      if (!ctx.filename?.endsWith(`${sep}apps${sep}landing${sep}index.html`)) return html;
      return html.replace("</head>", `    ${script}\n  </head>`);
    },
  };
}

function legalPages(): Plugin {
  return {
    name: "legal-pages",
    transformIndexHtml: {
      order: "pre",
      handler(html, ctx) {
        const filename = ctx.filename ?? "";
        const entry = legalEntries.find((item) => filename.endsWith(item.suffix));
        if (!entry) return html;
        const markdown = readFileSync(resolve(repoRoot, entry.markdown), "utf8");
        const sprite = readFileSync(resolve(root, "src/sprite.svg"), "utf8");
        const article = renderLegalMarkdown(markdown);
        const body = renderLegalPageBody(article, sprite);
        const next = html.replace("<!-- legal-shell -->", body);
        const required = requiredLegalSentences[entry.markdown];
        if (next === html || !next.includes(required) || !next.includes('href="/"') || !next.includes("Back to home")) {
          throw new Error(`Legal page ${entry.markdown} did not render the required text.`);
        }
        return next;
      },
    },
  };
}

function legalCleanUrls(): Plugin {
  const rewrite = (middlewares: Connect.Server) => {
    middlewares.use((req, _res, next) => {
      const raw = req.url ?? "";
      const queryAt = raw.indexOf("?");
      const path = queryAt === -1 ? raw : raw.slice(0, queryAt);
      const search = queryAt === -1 ? "" : raw.slice(queryAt);
      const target = legalRoutes[path];
      if (target) req.url = `${target}${search}`;
      next();
    });
  };
  return {
    name: "legal-clean-urls",
    configureServer(server) {
      rewrite(server.middlewares);
    },
    configurePreviewServer(server) {
      rewrite(server.middlewares);
    },
  };
}

export default defineConfig({
  // Pas de repli SPA : un installateur absent doit répondre 404, pas la page HTML.
  appType: "mpa",
  plugins: [react(), faqJsonLd(), legalPages(), legalCleanUrls()],
  build: {
    rollupOptions: {
      input: {
        main: resolve(root, "index.html"),
        codeSigningPolicy: resolve(root, "code-signing-policy/index.html"),
        privacy: resolve(root, "privacy/index.html"),
      },
    },
  },
});
