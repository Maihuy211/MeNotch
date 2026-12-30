import { useCallback, useEffect, useRef, useState } from "react";
import { Linking, Platform } from "react-native";
import * as Clipboard from "expo-clipboard";
import * as Crypto from "expo-crypto";
import * as Haptics from "expo-haptics";
import * as SecureStore from "expo-secure-store";
import {
  deriveRoomAesKey,
  E2eeEnvelope,
  openE2eeEnvelope,
  parseMeNotchQrUrl,
  sealE2eeEnvelope,
} from "./crypto";
import { discoverLanLaptops } from "./lanDiscovery";
import {
  ChatMessage,
  DEFAULT_LAUNCHABLES,
  DEFAULT_SNAPSHOT,
  DiscoveredLaptop,
  LaptopSnapshot,
  LaunchableApp,
  RemoteConfig,
  RunningAppInfo,
  ScreenPeekFrame,
  SkillItem,
  WallpaperEntry,
} from "./types";

const SECURE_CFG_KEY = "menotch_remote_native_cfg_v1";

export type ConnectionStatus = "idle" | "connecting" | "connected" | "offline" | "error";

export interface PairingModalState {
  visible: boolean;
  pin: string;
}

export function useRemoteClient() {
  const [cfg, setCfg] = useState<RemoteConfig>({});
  const [status, setStatus] = useState<ConnectionStatus>("idle");
  const [statusText, setStatusText] = useState<string>("Tìm Wi-Fi");
  const [discoveredLaptops, setDiscoveredLaptops] = useState<DiscoveredLaptop[]>([]);
  const [wifiScanning, setWifiScanning] = useState<boolean>(false);
  const [wifiScanPct, setWifiScanPct] = useState<number>(0);
  const [wifiScanError, setWifiScanError] = useState<string>("");
  const [snap, setSnap] = useState<LaptopSnapshot>(DEFAULT_SNAPSHOT);
  const [wallpapers, setWallpapers] = useState<WallpaperEntry[]>([]);
  const [runningApps, setRunningApps] = useState<RunningAppInfo[]>([]);
  const [launchables, setLaunchables] = useState<LaunchableApp[]>(DEFAULT_LAUNCHABLES);
  const [skills, setSkills] = useState<SkillItem[]>([
    { trigger: "/hoc-bai", name: "Học bài" },
    { trigger: "/thuyet-trinh", name: "Thuyết trình" },
    { trigger: "/chill-dem", name: "Chill đêm" },
    { trigger: "/don-dep", name: "Dọn dẹp" },
  ]);
  const [chatLog, setChatLog] = useState<ChatMessage[]>([
    {
      id: "welcome",
      role: "bot",
      text: 'Xin chào! Bạn có thể ra lệnh điều khiển Laptop trực tiếp (vd: "kiểm tra các app đang chạy", "giảm sáng 45% và bật nhạc mưa", "rung chuông tìm máy") hoặc bấm /skill ở trên.',
    },
  ]);
  const [quotaLabel, setQuotaLabel] = useState<string>("Free AI");
  const [screenPeek, setScreenPeek] = useState<ScreenPeekFrame | null>(null);
  const [peekLoading, setPeekLoading] = useState<boolean>(false);
  const [clipboardText, setClipboardText] = useState<string>("");
  const [toastMsg, setToastMsg] = useState<string>("");
  const [pairingModal, setPairingModal] = useState<PairingModalState>({ visible: false, pin: "" });

  const cfgRef = useRef<RemoteConfig>({});
  const wsRef = useRef<WebSocket | null>(null);
  const aesKeyRef = useRef<Uint8Array | null>(null);
  const isRelayRef = useRef<boolean>(false);
  const txSeqRef = useRef<number>(1);
  const lastRxSeqRef = useRef<number>(0);
  const reconnectTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const toastTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const scanAbortRef = useRef<AbortController | null>(null);

  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
    if (toastTimerRef.current) clearTimeout(toastTimerRef.current);
    toastTimerRef.current = setTimeout(() => setToastMsg(""), 2800);
  }, []);

  const persistConfig = useCallback(async (next: RemoteConfig) => {
    cfgRef.current = next;
    setCfg(next);
    try {
      await SecureStore.setItemAsync(SECURE_CFG_KEY, JSON.stringify(next));
    } catch {
      // Fallback safely if SecureStore unavailable on simulator
    }
  }, []);

  const sendRawPacket = useCallback(
    (packet: Record<string, unknown>, quiet = false): boolean => {
      const ws = wsRef.current;
      if (!ws || ws.readyState !== WebSocket.OPEN) {
        if (!quiet) showToast("Chưa kết nối Laptop — bấm nút QR góc trên để ghép đôi");
        return false;
      }
      const cur = cfgRef.current;
      const fullPayload = {
        ...packet,
        device_id: cur.deviceId || "phone-native",
        token: cur.deviceToken || "",
      };
      try {
        if (isRelayRef.current && aesKeyRef.current && cur.room) {
          const iv = Crypto.getRandomBytes(12);
          const seq = txSeqRef.current++;
          const env = sealE2eeEnvelope(aesKeyRef.current, cur.room, seq, fullPayload, iv);
          ws.send(JSON.stringify(env));
        } else {
          ws.send(JSON.stringify(fullPayload));
        }
        return true;
      } catch (err) {
        if (!quiet) showToast(`Lỗi gửi lệnh: ${String(err)}`);
        return false;
      }
    },
    [showToast]
  );

  const handleIncomingMessage = useCallback(
    (msg: Record<string, unknown>) => {
      if (msg.sys === "host_offline") {
        setStatus("offline");
        setStatusText("Laptop tắt");
        return;
      }
      if (msg.sys === "host_online") {
        setStatus("connected");
        setStatusText("4G E2EE");
        sendRawPacket({ type: "hello" }, true);
        return;
      }

      const kind = String(msg.type || "");
      if (kind === "pair_accepted") {
        const tok = String(msg.device_token || "");
        const next: RemoteConfig = { ...cfgRef.current, deviceToken: tok, invite: "" };
        void persistConfig(next);
        setPairingModal({ visible: false, pin: "" });
        void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
        showToast("Đã ghép đôi thành công!");
        sendRawPacket({ type: "hello" }, true);
        return;
      }
      if (kind === "pair_rejected") {
        const reason = String(msg.reason || "Laptop đã từ chối ghép đôi");
        const next: RemoteConfig = { ...cfgRef.current, invite: "" };
        void persistConfig(next);
        setPairingModal({ visible: false, pin: "" });
        void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Error);
        setStatus("error");
        setStatusText("Quét QR mới");
        showToast(reason);
        return;
      }
      if (kind === "auth_required") {
        const reason = String(msg.reason || "Phiên đã thu hồi — hãy quét mã QR mới");
        const next: RemoteConfig = { ...cfgRef.current, deviceToken: "" };
        void persistConfig(next);
        setStatus("error");
        setStatusText("Quét QR mới");
        showToast(reason);
        return;
      }
      if (kind === "snapshot" && msg.data && typeof msg.data === "object") {
        setSnap((prev) => ({ ...prev, ...(msg.data as Partial<LaptopSnapshot>) }));
        return;
      }
      if (kind === "wallpapers" && Array.isArray(msg.items)) {
        setWallpapers(msg.items as WallpaperEntry[]);
        return;
      }
      if (kind === "running_apps" && Array.isArray(msg.items)) {
        setRunningApps(msg.items as RunningAppInfo[]);
        if (Array.isArray(msg.launchable) && msg.launchable.length > 0) {
          setLaunchables(msg.launchable as LaunchableApp[]);
        }
        return;
      }
      if (kind === "screen_peek") {
        setPeekLoading(false);
        if (!msg.ok || !msg.image_base64) {
          showToast(`Chụp màn hình lỗi: ${String(msg.error || "Không rõ")}`);
          return;
        }
        const now = new Date();
        const hhmm = now.toTimeString().slice(0, 8);
        setScreenPeek({
          dataUri: `data:image/jpeg;base64,${String(msg.image_base64)}`,
          width: Number(msg.width || 1280),
          height: Number(msg.height || 720),
          cursorX: typeof msg.cursor_x === "number" ? msg.cursor_x : undefined,
          cursorY: typeof msg.cursor_y === "number" ? msg.cursor_y : undefined,
          timeLabel: hhmm,
        });
        return;
      }
      if (kind === "clipboard_data") {
        const txt = String(msg.text || "");
        setClipboardText(txt);
        if (txt) {
          void Clipboard.setStringAsync(txt);
          showToast("Đã lấy & sao chép Clipboard Laptop!");
        } else {
          showToast("Clipboard Laptop đang trống");
        }
        return;
      }
      if (kind === "skills" && Array.isArray(msg.items) && msg.items.length > 0) {
        setSkills(msg.items as SkillItem[]);
        return;
      }
      if (kind === "tool_result") {
        const ok = Boolean(msg.ok);
        const text = String(msg.message || "");
        showToast(ok ? text : `Lỗi: ${text}`);
        return;
      }
      if (kind === "ai_reply") {
        const reply = String(msg.text || msg.error || "");
        setChatLog((prev) => [
          ...prev,
          { id: `bot_${Date.now()}_${Math.random()}`, role: "bot", text: reply },
        ]);
        if (msg.quota_remaining !== undefined) {
          setQuotaLabel(`Còn ${String(msg.quota_remaining)} lượt`);
        }
      }
    },
    [persistConfig, sendRawPacket, showToast]
  );

  const connectWithConfig = useCallback(
    (target: RemoteConfig) => {
      if (reconnectTimerRef.current) {
        clearTimeout(reconnectTimerRef.current);
        reconnectTimerRef.current = null;
      }
      if (wsRef.current) {
        try {
          wsRef.current.onclose = null;
          wsRef.current.close();
        } catch {
          // ignore close errors
        }
        wsRef.current = null;
      }

      let wsUrl = "";
      if (target.mode === "lan" && target.lanWsUrl) {
        isRelayRef.current = false;
        aesKeyRef.current = null;
        wsUrl = target.lanWsUrl;
      } else if (target.mode === "4g" && target.room && target.secret && target.relay) {
        try {
          aesKeyRef.current = deriveRoomAesKey(target.secret, target.room);
          isRelayRef.current = true;
          txSeqRef.current = 1;
          lastRxSeqRef.current = 0;
          const wsBase = target.relay.replace(/^http/i, "ws").replace(/\/+$/, "");
          wsUrl = `${wsBase}/relay/${encodeURIComponent(target.room)}?role=client`;
        } catch (err) {
          setStatus("error");
          setStatusText("Lỗi khóa E2EE");
          showToast(`Khóa mã hóa không hợp lệ: ${String(err)}`);
          return;
        }
      } else {
        setStatus("idle");
        setStatusText("Quét QR");
        return;
      }

      setStatus("connecting");
      setStatusText("Đang nối...");
      const ws = new WebSocket(wsUrl);
      wsRef.current = ws;

      ws.onopen = () => {
        setStatus("connected");
        setStatusText(isRelayRef.current ? "4G E2EE" : "LAN Wi-Fi");
        const cur = cfgRef.current;
        if (!cur.deviceToken) {
          const pin = String(Math.floor(100000 + Math.random() * 900000));
          setPairingModal({ visible: true, pin });
          const label = Platform.OS === "ios" ? "iPhone (App)" : "Android (App)";
          sendRawPacket(
            {
              type: "pair_request",
              pin,
              invite: cur.invite || "",
              via: cur.via || (cur.invite ? "qr" : "lan_discover"),
              label,
            },
            true
          );
        } else {
          sendRawPacket({ type: "hello" }, true);
        }
      };

      ws.onmessage = (ev) => {
        try {
          const parsed = JSON.parse(String(ev.data)) as Record<string, unknown>;
          if (parsed.sys) {
            handleIncomingMessage(parsed);
            return;
          }
          if (
            parsed.v === 1 &&
            typeof parsed.ct === "string" &&
            aesKeyRef.current &&
            cfgRef.current.room
          ) {
            const { data, nextSeq } = openE2eeEnvelope(
              aesKeyRef.current,
              cfgRef.current.room,
              parsed as unknown as E2eeEnvelope,
              lastRxSeqRef.current
            );
            lastRxSeqRef.current = nextSeq;
            handleIncomingMessage(data);
            return;
          }
          handleIncomingMessage(parsed);
        } catch {
          // ignore malformed or replayed frames
        }
      };

      ws.onerror = () => {
        setStatus("error");
        setStatusText("Mất kết nối");
      };

      ws.onclose = () => {
        if (wsRef.current !== ws) return;
        setStatus("connecting");
        setStatusText("Đang nối lại...");
        reconnectTimerRef.current = setTimeout(() => {
          connectWithConfig(cfgRef.current);
        }, 3200);
      };
    },
    [handleIncomingMessage, sendRawPacket, showToast]
  );

  const scanWifiLaptops = useCallback(async () => {
    if (scanAbortRef.current) {
      scanAbortRef.current.abort();
    }
    const ctrl = new AbortController();
    scanAbortRef.current = ctrl;
    setWifiScanning(true);
    setWifiScanPct(5);
    setWifiScanError("");
    setDiscoveredLaptops([]);

    // Extract last known LAN IP if available for instant <60ms first hit
    const prevWs = cfgRef.current.lanWsUrl || "";
    const ipMatch = prevWs.match(/^ws:\/\/(\d+\.\d+\.\d+\.\d+)/);
    const lastKnownIp = ipMatch ? ipMatch[1] : undefined;

    const result = await discoverLanLaptops({
      lastKnownIp,
      signal: ctrl.signal,
      onFound: (laptop) => {
        setDiscoveredLaptops((prev) =>
          prev.some((x) => x.ip === laptop.ip && x.port === laptop.port)
            ? prev
            : [...prev, laptop]
        );
      },
      onProgress: (pct) => {
        setWifiScanPct(pct);
      },
    });

    if (!ctrl.signal.aborted) {
      setWifiScanning(false);
      setWifiScanPct(100);
      if (result.error) {
        setWifiScanError(result.error);
      } else if (result.laptops.length === 0) {
        setWifiScanError(
          "Chưa thấy Laptop nào bật LAN Wi-Fi. Hãy mở MeNotch trên Laptop → bật 'LAN Wi-Fi' rồi bấm Tìm lại."
        );
      }
    }
  }, []);

  const connectFromQrUrl = useCallback(
    async (rawUrl: string): Promise<boolean> => {
      const parsed = parseMeNotchQrUrl(rawUrl);
      if (!parsed) {
        showToast("Mã QR hoặc địa chỉ IP không hợp lệ");
        return false;
      }
      const prev = cfgRef.current;
      const sameRoom =
        parsed.mode === "4g" && prev.mode === "4g" && prev.room === parsed.room;
      const sameLan =
        parsed.mode === "lan" && prev.mode === "lan" && prev.lanWsUrl === parsed.lanWsUrl;
      const deviceId =
        prev.deviceId || `app-${Math.random().toString(36).slice(2, 10)}`;

      const next: RemoteConfig = {
        mode: parsed.mode,
        lanWsUrl: parsed.lanWsUrl,
        lastHost: parsed.host || prev.lastHost,
        via: parsed.via,
        room: parsed.room,
        secret: parsed.secret,
        relay: parsed.relay,
        invite: parsed.invite,
        deviceId,
        deviceToken: sameRoom || sameLan ? prev.deviceToken : "",
      };
      await persistConfig(next);
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
      showToast(
        parsed.mode === "4g"
          ? "Đã nhận mã 4G E2EE — đang kết nối..."
          : `Đang kết nối Wi-Fi tới ${parsed.host || "Laptop"}...`
      );
      connectWithConfig(next);
      return true;
    },
    [connectWithConfig, persistConfig, showToast]
  );

  const connectToDiscoveredLan = useCallback(
    async (ip: string, port = 48721, hostName?: string): Promise<boolean> => {
      const prev = cfgRef.current;
      const lanWsUrl = `ws://${ip}:${port}/ws`;
      const sameLan = prev.mode === "lan" && prev.lanWsUrl === lanWsUrl;
      const deviceId =
        prev.deviceId || `app-${Math.random().toString(36).slice(2, 10)}`;
      const next: RemoteConfig = {
        mode: "lan",
        lanWsUrl,
        lastHost: hostName || ip,
        via: "lan_discover",
        invite: "",
        deviceId,
        deviceToken: sameLan ? prev.deviceToken : "",
      };
      await persistConfig(next);
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
      showToast(`Đang kết nối Wi-Fi tới ${hostName || ip}...`);
      connectWithConfig(next);
      return true;
    },
    [connectWithConfig, persistConfig, showToast]
  );

  // Load saved pairing securely on startup + listen for menotch://pair deep links
  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        const initialUrl = await Linking.getInitialURL();
        if (mounted && initialUrl && initialUrl.toLowerCase().startsWith("menotch://")) {
          await connectFromQrUrl(initialUrl);
          return;
        }
        const raw = await SecureStore.getItemAsync(SECURE_CFG_KEY);
        if (!mounted) return;
        if (raw) {
          const saved = JSON.parse(raw) as RemoteConfig;
          cfgRef.current = saved;
          setCfg(saved);
          connectWithConfig(saved);
        } else {
          // Fresh install: auto-scan Wi-Fi immediately so user sees Laptop in 1-2s!
          void scanWifiLaptops();
        }
      } catch {
        void scanWifiLaptops();
      }
    })();

    const linkSub = Linking.addEventListener("url", ({ url }) => {
      if (url && url.toLowerCase().startsWith("menotch://")) {
        void connectFromQrUrl(url);
      }
    });

    return () => {
      mounted = false;
      linkSub.remove();
      scanAbortRef.current?.abort();
      if (reconnectTimerRef.current) clearTimeout(reconnectTimerRef.current);
      if (wsRef.current) {
        try {
          wsRef.current.onclose = null;
          wsRef.current.close();
        } catch {
          // ignore
        }
      }
    };
  }, [connectFromQrUrl, connectWithConfig, scanWifiLaptops]);

  const reconnectNow = useCallback(() => {
    connectWithConfig(cfgRef.current);
  }, [connectWithConfig]);

  const forgetPairing = useCallback(async () => {
    if (reconnectTimerRef.current) clearTimeout(reconnectTimerRef.current);
    if (wsRef.current) {
      try {
        wsRef.current.onclose = null;
        wsRef.current.close();
      } catch {
        // ignore
      }
      wsRef.current = null;
    }
    aesKeyRef.current = null;
    cfgRef.current = {};
    setCfg({});
    setStatus("idle");
    setStatusText("Tìm Wi-Fi");
    setRunningApps([]);
    setScreenPeek(null);
    try {
      await SecureStore.deleteItemAsync(SECURE_CFG_KEY);
    } catch {
      // ignore
    }
    showToast("Đã xóa phiên ghép đôi khỏi điện thoại");
  }, [showToast]);

  const sendTool = useCallback(
    (tool: string, args: Record<string, unknown>, powerPin?: string) => {
      void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
      const pkt: Record<string, unknown> = { type: "tool", tool, args };
      if (powerPin !== undefined) pkt.power_pin = powerPin;
      sendRawPacket(pkt);
    },
    [sendRawPacket]
  );

  const sendInput = useCallback(
    (action: string, args: Record<string, unknown>) => {
      sendRawPacket({ type: "tool", tool: "remote_input", args: { action, ...args } }, true);
    },
    [sendRawPacket]
  );

  const uploadWallpaper = useCallback(
    (name: string, imageBase64: string) => {
      showToast("Đang gửi ảnh nền lên Laptop...");
      sendRawPacket({
        type: "upload_wallpaper",
        name,
        image_base64: imageBase64,
        fit: "fill",
      });
    },
    [sendRawPacket, showToast]
  );

  const refreshApps = useCallback(() => {
    void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
    sendRawPacket({ type: "request_apps" });
  }, [sendRawPacket]);

  const requestScreenPeek = useCallback(
    (opts?: { width?: number; quality?: number; quiet?: boolean }) => {
      const quiet = Boolean(opts?.quiet);
      if (!quiet) {
        void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium);
        setPeekLoading(true);
      }
      const ok = sendRawPacket(
        {
          type: "request_screen_peek",
          width: opts?.width ?? 1280,
          quality: opts?.quality ?? 0.85,
        },
        quiet
      );
      if (!quiet) {
        if (!ok) {
          setPeekLoading(false);
        } else {
          setTimeout(() => setPeekLoading(false), 6000);
        }
      }
    },
    [sendRawPacket]
  );

  const syncClipboard = useCallback(
    (action: "pull" | "push", text = "") => {
      void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
      if (action === "push" && !text.trim()) {
        showToast("Hãy nhập hoặc dán nội dung cần gửi trước");
        return;
      }
      sendRawPacket({ type: "clipboard_sync", action, text });
    },
    [sendRawPacket, showToast]
  );

  const sendAiPrompt = useCallback(
    (prompt: string) => {
      const clean = prompt.trim();
      if (!clean) return;
      void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
      setChatLog((prev) => [
        ...prev,
        { id: `u_${Date.now()}_${Math.random()}`, role: "user", text: clean },
      ]);
      sendRawPacket({ type: "ai_chat", prompt: clean });
    },
    [sendRawPacket]
  );

  return {
    cfg,
    isLanMode: cfg.mode === "lan",
    status,
    statusText,
    discoveredLaptops,
    wifiScanning,
    wifiScanPct,
    wifiScanError,
    scanWifiLaptops,
    connectToDiscoveredLan,
    snap,
    wallpapers,
    runningApps,
    launchables,
    skills,
    chatLog,
    quotaLabel,
    screenPeek,
    peekLoading,
    clipboardText,
    setClipboardText,
    toastMsg,
    showToast,
    pairingModal,
    closePairingModal: () => setPairingModal({ visible: false, pin: "" }),
    connectFromQrUrl,
    reconnectNow,
    forgetPairing,
    sendTool,
    sendInput,
    uploadWallpaper,
    refreshApps,
    requestScreenPeek,
    syncClipboard,
    sendAiPrompt,
  };
}
