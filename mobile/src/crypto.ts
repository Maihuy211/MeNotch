import { gcm } from "@noble/ciphers/aes.js";
import { hkdf } from "@noble/hashes/hkdf.js";
import { sha256 } from "@noble/hashes/sha2.js";

const B64_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const B64_LOOKUP = new Uint8Array(256).fill(255);
for (let i = 0; i < B64_CHARS.length; i++) {
  B64_LOOKUP[B64_CHARS.charCodeAt(i)] = i;
}
B64_LOOKUP["+".charCodeAt(0)] = 62;
B64_LOOKUP["/".charCodeAt(0)] = 63;

export function utf8Encode(str: string): Uint8Array {
  return new TextEncoder().encode(str);
}

export function utf8Decode(bytes: Uint8Array): string {
  return new TextDecoder().decode(bytes);
}

export function base64UrlEncode(bytes: Uint8Array): string {
  let out = "";
  let i = 0;
  while (i < bytes.length) {
    const b0 = bytes[i++];
    const has1 = i < bytes.length;
    const b1 = has1 ? bytes[i++] : 0;
    const has2 = i < bytes.length;
    const b2 = has2 ? bytes[i++] : 0;

    out += B64_CHARS[(b0 >> 2) & 63];
    out += B64_CHARS[((b0 & 3) << 4) | ((b1 >> 4) & 15)];
    if (has1) out += B64_CHARS[((b1 & 15) << 2) | ((b2 >> 6) & 3)];
    if (has2) out += B64_CHARS[b2 & 63];
  }
  return out;
}

export function base64UrlDecode(str: string): Uint8Array {
  const clean = str.trim().replace(/=+$/, "");
  const out: number[] = [];
  let buf = 0;
  let bits = 0;
  for (let i = 0; i < clean.length; i++) {
    const code = clean.charCodeAt(i);
    const val = code < 256 ? B64_LOOKUP[code] : 255;
    if (val === 255) continue;
    buf = (buf << 6) | val;
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out.push((buf >> bits) & 255);
    }
  }
  return new Uint8Array(out);
}

/**
 * Derives the 256-bit AES-GCM session key using HKDF-SHA256 matching `src/services/crypto_e2e.rs`:
 *   IKM  = base64url_decode(room_secret)
 *   salt = UTF-8(room_id)
 *   info = "menotch-e2ee-v1"
 */
export function deriveRoomAesKey(secretB64Url: string, roomId: string): Uint8Array {
  const ikm = base64UrlDecode(secretB64Url);
  return hkdf(sha256, ikm, utf8Encode(roomId), utf8Encode("menotch-e2ee-v1"), 32);
}

export interface E2eeEnvelope {
  v: 1;
  seq: number;
  iv: string;
  ct: string;
}

export function sealE2eeEnvelope(
  aesKey: Uint8Array,
  roomId: string,
  seq: number,
  payload: unknown,
  ivBytes: Uint8Array
): E2eeEnvelope {
  if (ivBytes.length !== 12) {
    throw new Error("AES-GCM IV must be 12 bytes");
  }
  const aad = utf8Encode(`${roomId}:${seq}`);
  const plain = utf8Encode(JSON.stringify(payload));
  const cipher = gcm(aesKey, ivBytes, aad);
  const ct = cipher.encrypt(plain);
  return {
    v: 1,
    seq,
    iv: base64UrlEncode(ivBytes),
    ct: base64UrlEncode(ct),
  };
}

export function openE2eeEnvelope(
  aesKey: Uint8Array,
  roomId: string,
  env: E2eeEnvelope,
  lastRxSeq: number
): { data: Record<string, unknown>; nextSeq: number } {
  if (env.v !== 1 || !env.iv || !env.ct) {
    throw new Error("Invalid E2EE envelope");
  }
  if (env.seq <= lastRxSeq) {
    throw new Error(`Replay rejected: seq ${env.seq} <= ${lastRxSeq}`);
  }
  const aad = utf8Encode(`${roomId}:${env.seq}`);
  const iv = base64UrlDecode(env.iv);
  const ct = base64UrlDecode(env.ct);
  const cipher = gcm(aesKey, iv, aad);
  const plain = cipher.decrypt(ct);
  return {
    data: JSON.parse(utf8Decode(plain)) as Record<string, unknown>,
    nextSeq: env.seq,
  };
}

export interface ParsedQrTarget {
  mode: "lan" | "4g";
  lanWsUrl?: string;
  host?: string;
  port?: number;
  room?: string;
  secret?: string;
  relay?: string;
  invite: string;
  via: "qr" | "lan_discover";
}

function parseKvQuery(queryPart: string): Record<string, string> {
  const clean = queryPart.replace(/^[#?]/, "");
  const out: Record<string, string> = {};
  for (const pair of clean.split("&")) {
    const idx = pair.indexOf("=");
    if (idx <= 0) continue;
    try {
      const k = decodeURIComponent(pair.slice(0, idx).trim());
      const v = decodeURIComponent(pair.slice(idx + 1).trim());
      out[k] = v;
    } catch {
      const k = pair.slice(0, idx).trim();
      const v = pair.slice(idx + 1).trim();
      out[k] = v;
    }
  }
  return out;
}

/**
 * Parses:
 *  1. Native App deep-link QR (`menotch://pair?mode=lan&host=192.168.1.5&port=48721&invite=...`)
 *  2. Native App 4G deep-link QR (`menotch://pair?mode=4g&room=...&secret=...&relay=...&invite=...`)
 *  3. Direct LAN IP or host:port (`192.168.1.5` or `192.168.1.5:48721`)
 *  4. Legacy `http://.../#invite=...` or `https://...#room=...` URLs
 */
export function parseMeNotchQrUrl(raw: string): ParsedQrTarget | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;

  // 1) Native deep-link scheme: menotch://pair?...
  if (/^menotch:\/\//i.test(trimmed)) {
    const qIdx = trimmed.indexOf("?");
    const params = qIdx >= 0 ? parseKvQuery(trimmed.slice(qIdx + 1)) : {};
    if (params.mode === "4g" && params.room && params.secret && params.relay) {
      return {
        mode: "4g",
        room: params.room,
        secret: params.secret,
        relay: params.relay.replace(/\/+$/, ""),
        invite: params.invite || "",
        via: "qr",
      };
    }
    if (params.host) {
      const port = Number(params.port || 48721) || 48721;
      return {
        mode: "lan",
        host: params.host,
        port,
        lanWsUrl: `ws://${params.host}:${port}/ws`,
        invite: params.invite || "",
        via: params.invite ? "qr" : "lan_discover",
      };
    }
    return null;
  }

  // 2) Direct IPv4[:port] input (e.g. "192.168.1.12" or "192.168.1.12:48721")
  const ipMatch = trimmed.match(/^(\d{1,3}(?:\.\d{1,3}){3})(?::(\d{2,5}))?$/);
  if (ipMatch) {
    const host = ipMatch[1];
    const port = Number(ipMatch[2] || 48721) || 48721;
    return {
      mode: "lan",
      host,
      port,
      lanWsUrl: `ws://${host}:${port}/ws`,
      invite: "",
      via: "lan_discover",
    };
  }

  // 3) Legacy HTTP/HTTPS fragment URLs
  const hashIdx = trimmed.indexOf("#");
  const basePart = hashIdx >= 0 ? trimmed.slice(0, hashIdx) : trimmed;
  const hashParams = hashIdx >= 0 ? parseKvQuery(trimmed.slice(hashIdx + 1)) : {};

  if (hashParams.room && hashParams.secret) {
    let relay = hashParams.relay || "";
    if (!relay) {
      const m = basePart.match(/^(https?:\/\/[^/]+)/i);
      if (m) relay = m[1];
    }
    if (!relay) return null;
    return {
      mode: "4g",
      room: hashParams.room,
      secret: hashParams.secret,
      relay: relay.replace(/\/+$/, ""),
      invite: hashParams.invite || "",
      via: "qr",
    };
  }

  const lanMatch = basePart.match(/^https?:\/\/([^/?#]+)/i);
  if (lanMatch && lanMatch[1]) {
    const hostPort = lanMatch[1];
    const [h, p] = hostPort.split(":");
    return {
      mode: "lan",
      host: h,
      port: Number(p || 48721) || 48721,
      lanWsUrl: `ws://${hostPort}/ws`,
      invite: hashParams.invite || "",
      via: hashParams.invite ? "qr" : "lan_discover",
    };
  }

  return null;
}
