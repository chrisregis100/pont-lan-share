import assert from "node:assert/strict";
import test from "node:test";

import { formatBytes, formatEta, formatSpeed, percentOf, shortDir } from "../src/lib/format.ts";
import { parsePairing } from "../src/lib/pairing.ts";

test("formatBytes parle français", () => {
  assert.equal(formatBytes(0), "0 o");
  assert.equal(formatBytes(700), "700 o");
  assert.equal(formatBytes(1536), "1,5 Ko");
  assert.equal(formatBytes(700 * 1024 * 1024), "700 Mo");
  assert.equal(formatBytes(1024 * 1024 * 1024), "1 Go");
});

test("formatSpeed et la durée restante", () => {
  assert.equal(formatSpeed(12 * 1024 * 1024), "12 Mo/s");
  assert.equal(formatEta(40), "≈ 40 s restantes");
  assert.equal(formatEta(null), "");
});

test("percentOf reste entre 0 et 100", () => {
  assert.equal(percentOf(0, 0), 0);
  assert.equal(percentOf(744, 1200), 62);
});

test("shortDir garde les deux derniers dossiers", () => {
  assert.equal(shortDir("/home/regis/Téléchargements/Pont"), "Téléchargements/Pont");
});

test("parsePairing lit le JSON du QR et une IP", () => {
  const parsed = parsePairing(
    JSON.stringify({
      v: 1,
      alias: "Pixel de Régis",
      ip: "192.168.1.37",
      port: 53317,
      fingerprint: "ab".repeat(32),
      protocol: "https",
    }),
  );
  assert.equal(parsed?.address, "192.168.1.37:53317");
  assert.equal(parsed?.alias, "Pixel de Régis");
  assert.equal(parsePairing("10.0.0.8:53318")?.address, "10.0.0.8:53318");
  assert.equal(parsePairing("bonjour"), null);
});
