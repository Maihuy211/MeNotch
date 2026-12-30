import * as Network from "expo-network";
import { DiscoveredLaptop } from "./types";

const DEFAULT_PORT = 48721;
const PROBE_TIMEOUT_MS = 420;
const BATCH_SIZE = 32;

function isPrivateIpv4(ip: string): boolean {
  const parts = ip.split(".").map((n) => Number(n));
  if (parts.length !== 4 || parts.some((n) => !Number.isInteger(n) || n < 0 || n > 255)) {
    return false;
  }
  if (parts[0] === 192 && parts[1] === 168) return true;
  if (parts[0] === 10) return true;
  if (parts[0] === 172 && parts[1] >= 16 && parts[1] <= 31) return true;
  return false;
}

async function probeHost(
  ip: string,
  port: number,
  outerSignal?: AbortSignal
): Promise<DiscoveredLaptop | null> {
  if (outerSignal?.aborted) return null;
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), PROBE_TIMEOUT_MS);
  const onOuterAbort = () => controller.abort();
  outerSignal?.addEventListener("abort", onOuterAbort, { once: true });

  try {
    const res = await fetch(`http://${ip}:${port}/discover`, {
      method: "GET",
      signal: controller.signal,
      headers: { Accept: "application/json" },
    });
    if (!res.ok) return null;
    const data = (await res.json()) as Record<string, unknown>;
    if (data.app !== "MeNotch") return null;
    return {
      host: typeof data.host === "string" && data.host.trim() ? data.host.trim() : `Laptop (${ip})`,
      ip: typeof data.ip === "string" && data.ip.trim() ? data.ip.trim() : ip,
      port: typeof data.port === "number" && data.port > 0 ? data.port : port,
      version: typeof data.version === "string" ? data.version : "1.2.0",
    };
  } catch {
    return null;
  } finally {
    clearTimeout(timer);
    outerSignal?.removeEventListener("abort", onOuterAbort);
  }
}

export interface DiscoverOptions {
  port?: number;
  lastKnownIp?: string;
  onFound?: (laptop: DiscoveredLaptop) => void;
  onProgress?: (pct: number) => void;
  signal?: AbortSignal;
}

export interface DiscoverResult {
  laptops: DiscoveredLaptop[];
  phoneIp: string | null;
  error?: string;
}

/**
 * Automatically discovers MeNotch Desktop instances running LAN Wi-Fi Remote
 * on the phone's current Wi-Fi /24 subnet.
 */
export async function discoverLanLaptops(opts: DiscoverOptions = {}): Promise<DiscoverResult> {
  const port = opts.port ?? DEFAULT_PORT;
  const foundMap = new Map<string, DiscoveredLaptop>();

  let phoneIp: string | null = null;
  try {
    const state = await Network.getNetworkStateAsync();
    if (!state.isConnected) {
      return {
        laptops: [],
        phoneIp: null,
        error: "Điện thoại chưa kết nối Wi-Fi. Hãy bật Wi-Fi cùng mạng với Laptop.",
      };
    }
    const rawIp = await Network.getIpAddressAsync();
    if (rawIp && isPrivateIpv4(rawIp)) {
      phoneIp = rawIp;
    }
  } catch {
    // Fallback below if lastKnownIp exists
  }

  const candidates: string[] = [];
  if (opts.lastKnownIp && isPrivateIpv4(opts.lastKnownIp)) {
    candidates.push(opts.lastKnownIp);
  }

  if (phoneIp) {
    const octets = phoneIp.split(".");
    const prefix = `${octets[0]}.${octets[1]}.${octets[2]}`;
    const selfLast = Number(octets[3]);
    // Prioritize common DHCP host offsets first for faster hits
    for (let i = 1; i <= 254; i++) {
      if (i === selfLast) continue;
      const ip = `${prefix}.${i}`;
      if (!candidates.includes(ip)) candidates.push(ip);
    }
  }

  if (candidates.length === 0) {
    return {
      laptops: [],
      phoneIp: null,
      error: "Không lấy được IP Wi-Fi nội bộ. Hãy đảm bảo đang nối Wi-Fi (không dùng 4G) hoặc nhập IP Laptop.",
    };
  }

  // Fast-path check for lastKnownIp before full sweep
  let startIndex = 0;
  if (opts.lastKnownIp && candidates[0] === opts.lastKnownIp) {
    const hit = await probeHost(candidates[0], port, opts.signal);
    startIndex = 1;
    if (hit) {
      foundMap.set(`${hit.ip}:${hit.port}`, hit);
      opts.onFound?.(hit);
    }
  }

  const total = candidates.length;
  for (let i = startIndex; i < total; i += BATCH_SIZE) {
    if (opts.signal?.aborted) break;
    const batch = candidates.slice(i, i + BATCH_SIZE);
    const results = await Promise.all(batch.map((ip) => probeHost(ip, port, opts.signal)));
    for (const hit of results) {
      if (hit) {
        const key = `${hit.ip}:${hit.port}`;
        if (!foundMap.has(key)) {
          foundMap.set(key, hit);
          opts.onFound?.(hit);
        }
      }
    }
    const pct = Math.min(100, Math.round(((i + batch.length) / total) * 100));
    opts.onProgress?.(pct);
  }

  return {
    laptops: Array.from(foundMap.values()),
    phoneIp,
  };
}
