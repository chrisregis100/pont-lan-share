const attributionSentences = new Set<string>([
  "Free code signing provided by SignPath.io, certificate by SignPath Foundation.",
  "This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.",
]);

const policyHrefs: Record<string, string> = {
  "PRIVACY.md": "/privacy",
  "./PRIVACY.md": "/privacy",
  "CODE_SIGNING_POLICY.md": "/code-signing-policy",
  "./CODE_SIGNING_POLICY.md": "/code-signing-policy",
};

export const requiredLegalSentences: Record<string, string> = {
  "CODE_SIGNING_POLICY.md": "Free code signing provided by SignPath.io, certificate by SignPath Foundation.",
  "PRIVACY.md":
    "This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.",
};

interface OpenList {
  kind: "ul" | "ol";
  items: string[];
}

function escapeHtml(value: string): string {
  return value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
}

function renderAnchor(label: string, href: string): string {
  const rewritten = policyHrefs[href] ?? href;
  const external = rewritten.startsWith("https://") || rewritten.startsWith("http://");
  const rel = external ? ' target="_blank" rel="noopener noreferrer"' : "";
  return `<a href="${escapeHtml(rewritten)}"${rel}>${renderInline(label)}</a>`;
}

function renderLinksAndStrong(source: string): string {
  const pattern = /(\*\*[^*]+\*\*)|(\[[^\]]+\]\([^)\s]+\))/g;
  let html = "";
  let cursor = 0;
  for (const match of source.matchAll(pattern)) {
    const index = match.index ?? 0;
    html += escapeHtml(source.slice(cursor, index));
    const token = match[0];
    if (token.startsWith("**")) {
      html += `<strong>${escapeHtml(token.slice(2, -2))}</strong>`;
    } else {
      const link = /^\[([^\]]+)\]\(([^)\s]+)\)$/.exec(token);
      html += link ? renderAnchor(link[1], link[2]) : escapeHtml(token);
    }
    cursor = index + token.length;
  }
  html += escapeHtml(source.slice(cursor));
  return html;
}

function renderInline(source: string): string {
  const pieces = source.split(/(`[^`]+`)/g);
  let html = "";
  for (const piece of pieces) {
    if (piece.startsWith("`") && piece.endsWith("`") && piece.length >= 2) {
      html += `<code>${escapeHtml(piece.slice(1, -1))}</code>`;
      continue;
    }
    html += renderLinksAndStrong(piece);
  }
  return html;
}

export function renderLegalMarkdown(markdown: string): string {
  const lines = markdown.replaceAll("\r\n", "\n").replaceAll("\r", "\n").split("\n");
  const blocks: string[] = [];
  let paragraph: string[] = [];
  let list: OpenList | null = null;

  const flushParagraph = () => {
    if (paragraph.length === 0) return;
    const text = paragraph.join(" ").trim();
    paragraph = [];
    if (!text) return;
    const className = attributionSentences.has(text) ? ' class="legal-attribution"' : "";
    blocks.push(`<p${className}>${renderInline(text)}</p>`);
  };

  const flushList = () => {
    if (!list) return;
    const items = list.items.map((item) => `<li>${renderInline(item)}</li>`).join("");
    blocks.push(`<${list.kind}>${items}</${list.kind}>`);
    list = null;
  };

  for (const raw of lines) {
    const line = raw.trim();
    if (!line) {
      flushParagraph();
      flushList();
      continue;
    }

    const heading = /^(#{1,3}) (.+)$/.exec(line);
    if (heading) {
      flushParagraph();
      flushList();
      const level = heading[1].length;
      blocks.push(`<h${level}>${renderInline(heading[2].trim())}</h${level}>`);
      continue;
    }

    const bullet = /^- (.+)$/.exec(line);
    const numbered = /^(\d+)\. (.+)$/.exec(line);
    if (bullet || numbered) {
      flushParagraph();
      const kind = bullet ? "ul" : "ol";
      const item = bullet ? bullet[1] : (numbered?.[2] ?? "");
      if (!list || list.kind !== kind) {
        flushList();
        list = { kind, items: [] };
      }
      list.items.push(item.trim());
      continue;
    }

    flushList();
    paragraph.push(line);
  }

  flushParagraph();
  flushList();
  return blocks.join("\n");
}

function wordmark(label: string): string {
  return `<a class="${label}" href="/" aria-label="Pont, home"><svg viewBox="0 -1 73.91 21.79" aria-hidden="true"><use href="#logo"></use></svg></a>`;
}

export function renderLegalPageBody(articleHtml: string, sprite: string): string {
  return `${sprite}
<header class="wrap nav">
  ${wordmark("nav-logo")}
  <a class="btn btn-secondary btn-sm" href="/">Back to home</a>
</header>
<main class="legal wrap">
  <article class="legal-doc">
    ${articleHtml}
  </article>
  <p class="legal-back"><a href="/">Back to home</a></p>
</main>
<footer class="footer">
  <div class="wrap">
    ${wordmark("footer-logo")}
    <nav class="footer-links" aria-label="Site">
      <a href="/">Home</a>
      <a href="/code-signing-policy">Code signing policy</a>
      <a href="/privacy">Privacy</a>
    </nav>
  </div>
</footer>`;
}
