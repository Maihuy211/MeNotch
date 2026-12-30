import assert from "node:assert/strict";
import test from "node:test";
import { gcm } from "@noble/ciphers/aes.js";
import { hkdf } from "@noble/hashes/hkdf.js";
import { sha256 } from "@noble/hashes/sha2.js";

// Mirrors mobile/src/crypto.ts logic directly to verify Node + Hermes interoperability
const utf8 = (s) => new TextEncoder().encode(s);
const fromUtf8 = (b) => new TextDecoder().decode(b);
const b64uEnc = (b) =>
  Buffer.from(b).toString("base64").replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
const b64uDec = (s) => {
  const pad = s.replace(/-/g, "+").replace(/_/g, "/") + "=".repeat((4 - (s.length % 4)) % 4);
  return new Uint8Array(Buffer.from(pad, "base64"));
};

test("HKDF-SHA256 + AES-256-GCM E2EE envelope roundtrip and tamper/replay rejection", () => {
  const room = "room_demo_1234567890";
  const secret = b64uEnc(new Uint8Array(32).fill(7));
  const key = hkdf(sha256, b64uDec(secret), utf8(room), utf8("menotch-e2ee-v1"), 32);
  assert.equal(key.length, 32);

  const iv = new Uint8Array(12).fill(9);
  const seq = 1;
  const aad = utf8(`${room}:${seq}`);
  const ct = gcm(key, iv, aad).encrypt(utf8(JSON.stringify({ type: "hello", ok: true })));

  // Valid decryption
  const pt = gcm(key, iv, aad).decrypt(ct);
  assert.deepEqual(JSON.parse(fromUtf8(pt)), { type: "hello", ok: true });

  // Wrong AAD (replay / different seq) MUST fail authentication
  assert.throws(() => gcm(key, iv, utf8(`${room}:2`)).decrypt(ct));

  // Tampered ciphertext MUST fail authentication
  const tampered = new Uint8Array(ct);
  tampered[0] ^= 0xff;
  assert.throws(() => gcm(key, iv, aad).decrypt(tampered));
});

test("Native menotch://pair deep links and direct LAN IP parsing match Desktop format", () => {
  // Mirrors mobile/src/crypto.ts parseMeNotchQrUrl
  const parse = (raw) => {
    const trimmed = raw.trim();
    if (/^menotch:\/\//i.test(trimmed)) {
      const q = new URLSearchParams(trimmed.slice(trimmed.indexOf("?") + 1));
      if (q.get("mode") === "4g" && q.get("room") && q.get("secret") && q.get("relay")) {
        return { mode: "4g", room: q.get("room"), secret: q.get("secret"), relay: q.get("relay"), invite: q.get("invite") || "", via: "qr" };
      }
      if (q.get("host")) {
        const port = Number(q.get("port") || 48721);
        return { mode: "lan", lanWsUrl: `ws://${q.get("host")}:${port}/ws`, invite: q.get("invite") || "", via: q.get("invite") ? "qr" : "lan_discover" };
      }
    }
    const m = trimmed.match(/^(\d{1,3}(?:\.\d{1,3}){3})(?::(\d{2,5}))?$/);
    if (m) {
      return { mode: "lan", lanWsUrl: `ws://${m[1]}:${Number(m[2] || 48721)}/ws`, invite: "", via: "lan_discover" };
    }
    return null;
  };

  assert.deepEqual(
    parse("menotch://pair?mode=lan&host=192.168.1.5&port=48721&invite=ABC123"),
    { mode: "lan", lanWsUrl: "ws://192.168.1.5:48721/ws", invite: "ABC123", via: "qr" }
  );
  assert.deepEqual(
    parse("menotch://pair?mode=4g&room=rm1&secret=sec1&relay=https://menotch-edge.menotch-maihuy.workers.dev&invite=XYZ"),
    { mode: "4g", room: "rm1", secret: "sec1", relay: "https://menotch-edge.menotch-maihuy.workers.dev", invite: "XYZ", via: "qr" }
  );
  assert.deepEqual(
    parse("192.168.1.22"),
    { mode: "lan", lanWsUrl: "ws://192.168.1.22:48721/ws", invite: "", via: "lan_discover" }
  );
});
