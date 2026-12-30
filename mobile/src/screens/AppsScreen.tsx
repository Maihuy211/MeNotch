import React, { useMemo, useState } from "react";
import { Image, Pressable, StyleSheet, Text, TextInput, View } from "react-native";
import {
  AppWindow,
  ArrowUpRight,
  Bot,
  Clipboard as ClipboardIcon,
  Eye,
  Maximize2,
  Minus,
  Monitor,
  Play,
  RefreshCw,
  Rocket,
  X,
} from "lucide-react-native";
import { GlassCard, LiveChip, PillButton, SectionHeader } from "../components/UiPrimitives";
import { MeNotchPalette } from "../theme";
import { LaunchableApp, LiveAgentSession, RunningAppInfo, ScreenPeekFrame } from "../types";

interface Props {
  pal: MeNotchPalette;
  runningApps: RunningAppInfo[];
  launchables: LaunchableApp[];
  liveAgents: LiveAgentSession[];
  screenPeek: ScreenPeekFrame | null;
  peekLoading: boolean;
  clipboardText: string;
  setClipboardText: (v: string) => void;
  refreshApps: () => void;
  requestScreenPeek: (opts?: { width?: number; quality?: number; quiet?: boolean }) => void;
  onOpenFullscreen: () => void;
  syncClipboard: (action: "pull" | "push", text?: string) => void;
  sendTool: (tool: string, args: Record<string, unknown>) => void;
}

export function AppsScreen({
  pal,
  runningApps,
  launchables,
  liveAgents,
  screenPeek,
  peekLoading,
  clipboardText,
  setClipboardText,
  refreshApps,
  requestScreenPeek,
  onOpenFullscreen,
  syncClipboard,
  sendTool,
}: Props) {
  const [query, setQuery] = useState("");
  const [confirmPid, setConfirmPid] = useState<number | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return runningApps;
    return runningApps.filter(
      (a) => a.title.toLowerCase().includes(q) || a.process_name.toLowerCase().includes(q)
    );
  }, [query, runningApps]);

  const onPressClose = (pid: number) => {
    if (confirmPid === pid) {
      setConfirmPid(null);
      sendTool("manage_apps_and_utilities", { action: "close_app", pid });
    } else {
      setConfirmPid(pid);
      setTimeout(() => {
        setConfirmPid((cur) => (cur === pid ? null : cur));
      }, 3500);
    }
  };

  return (
    <View>
      {/* Card 1: Live Screen Peek (Clean non-overlapping header + HD Fullscreen Zoom!) */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Eye size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Màn hình Laptop"
          right={
            <View style={styles.rowCenter}>
              <PillButton
                pal={pal}
                small
                primary
                disabled={peekLoading}
                label={peekLoading ? "Đang chụp..." : screenPeek ? "Chụp HD" : "Xem ngay"}
                onPress={() => requestScreenPeek({ width: 1440, quality: 0.88, quiet: false })}
              />
              <Pressable
                onPress={onOpenFullscreen}
                hitSlop={6}
                accessibilityLabel="Phóng to toàn màn hình HD"
                style={[styles.expandBtn, { backgroundColor: pal.skySoft, borderColor: pal.skyBdr }]}
              >
                <Maximize2 size={14} color={pal.sky} strokeWidth={2.2} />
              </Pressable>
            </View>
          }
        />

        <Pressable
          onPress={() => {
            if (screenPeek) onOpenFullscreen();
            else requestScreenPeek({ width: 1440, quality: 0.88, quiet: false });
          }}
          accessibilityRole="button"
          accessibilityLabel="Xem ảnh màn hình Laptop trực tiếp độ nét cao"
          style={[
            styles.peekBox,
            {
              backgroundColor: screenPeek ? "#000000" : pal.pillBg,
              borderColor: pal.cardBorder,
            },
          ]}
        >
          {screenPeek ? (
            <>
              <Image
                source={{ uri: screenPeek.dataUri }}
                style={styles.peekImg}
                resizeMode="contain"
                fadeDuration={0}
              />
              <View pointerEvents="none" style={styles.peekBadgeTop}>
                <Text style={styles.peekBadgeTxt}>
                  {screenPeek.width}×{screenPeek.height} · {screenPeek.timeLabel}
                </Text>
              </View>
              <View pointerEvents="none" style={styles.peekBadgeBot}>
                <Maximize2 size={11} color="#38bdf8" strokeWidth={2.2} />
                <Text style={styles.peekBadgeTxt}>Chạm để phóng to HD & điều khiển</Text>
              </View>
            </>
          ) : (
            <View style={styles.peekPlaceholder}>
              <Monitor size={28} color={pal.sky} strokeWidth={1.85} />
              <Text style={[styles.placeholderTxt, { color: pal.muted }]}>
                Bấm Xem ngay để xem màn hình Laptop sắc nét HD & phóng to điều khiển trực tiếp.
              </Text>
            </View>
          )}
        </Pressable>
      </GlassCard>

      {/* Card 2: Running Applications Manager */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<AppWindow size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Ứng dụng đang chạy"
          right={
            <View style={styles.rowCenter}>
              <LiveChip pal={pal} label={`${filtered.length} app`} tone="sky" />
              <PillButton
                pal={pal}
                small
                label="Làm mới"
                icon={<RefreshCw size={13} color={pal.ink} strokeWidth={2} />}
                onPress={refreshApps}
              />
            </View>
          }
        />

        <TextInput
          value={query}
          onChangeText={setQuery}
          placeholder="Lọc theo tên ứng dụng hoặc cửa sổ..."
          placeholderTextColor={pal.muted}
          style={[
            styles.input,
            { backgroundColor: pal.inputBg, borderColor: pal.cardBorder, color: pal.ink },
          ]}
        />

        {filtered.length === 0 ? (
          <Text style={[styles.emptyTxt, { color: pal.muted }]}>
            {runningApps.length > 0
              ? "Không có cửa sổ nào khớp từ khóa tìm kiếm."
              : "Kết nối Laptop rồi bấm Làm mới để xem danh sách ứng dụng & RAM đang mở."}
          </Text>
        ) : (
          <View style={styles.appList}>
            {filtered.map((app) => {
              const statusTxt = app.is_foreground
                ? "Đang mở trước"
                : app.is_minimized
                  ? "Đã thu nhỏ"
                  : "Đang chạy";
              const isConfirm = confirmPid === app.pid;
              return (
                <View
                  key={app.pid}
                  style={[
                    styles.appRow,
                    {
                      backgroundColor: app.is_foreground ? pal.skySoft : pal.pillBg,
                      borderColor: app.is_foreground ? pal.skyBdr : pal.cardBorder,
                    },
                  ]}
                >
                  <View style={styles.appLeft}>
                    <View
                      style={[
                        styles.appDot,
                        { backgroundColor: app.is_foreground ? pal.emerald : pal.muted },
                      ]}
                    />
                    <View style={styles.appText}>
                      <Text style={[styles.appTitle, { color: pal.ink }]} numberOfLines={1}>
                        {app.title}
                      </Text>
                      <Text style={[styles.appSub, { color: pal.muted }]} numberOfLines={1}>
                        {app.process_name} · {app.ram_mb} MB · {statusTxt}
                      </Text>
                    </View>
                  </View>

                  <View style={styles.appActs}>
                    <Pressable
                      onPress={() =>
                        sendTool("manage_apps_and_utilities", {
                          action: "focus_app",
                          pid: app.pid,
                        })
                      }
                      hitSlop={4}
                      accessibilityLabel={`Đưa ${app.process_name} lên trước`}
                      android_ripple={{ color: pal.ripple }}
                      style={[styles.actBtn, { backgroundColor: pal.card, borderColor: pal.cardBorder }]}
                    >
                      <ArrowUpRight size={15} color={pal.sky} strokeWidth={2} />
                    </Pressable>
                    <Pressable
                      onPress={() =>
                        sendTool("manage_apps_and_utilities", {
                          action: "minimize_app",
                          pid: app.pid,
                        })
                      }
                      hitSlop={4}
                      accessibilityLabel={`Thu nhỏ ${app.process_name}`}
                      android_ripple={{ color: pal.ripple }}
                      style={[styles.actBtn, { backgroundColor: pal.card, borderColor: pal.cardBorder }]}
                    >
                      <Minus size={15} color={pal.inkSoft} strokeWidth={2} />
                    </Pressable>
                    <Pressable
                      onPress={() => onPressClose(app.pid)}
                      hitSlop={4}
                      accessibilityLabel={`Đóng ${app.process_name}`}
                      android_ripple={{ color: pal.ripple }}
                      style={[
                        styles.actBtn,
                        isConfirm
                          ? { backgroundColor: pal.rose, borderColor: "transparent", paddingHorizontal: 10 }
                          : { backgroundColor: pal.roseSoft, borderColor: pal.roseBdr },
                      ]}
                    >
                      {isConfirm ? (
                        <Text style={styles.confirmTxt}>Đóng?</Text>
                      ) : (
                        <X size={15} color={pal.rose} strokeWidth={2} />
                      )}
                    </Pressable>
                  </View>
                </View>
              );
            })}
          </View>
        )}
      </GlassCard>

      {/* Card 3: Allowlisted Safe App Launcher */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Rocket size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Mở nhanh ứng dụng an toàn"
        />
        <View style={styles.launchWrap}>
          {launchables.map((item) => (
            <PillButton
              key={item.key}
              pal={pal}
              small
              label={item.label}
              icon={<Play size={12} color={pal.sky} strokeWidth={2.2} />}
              onPress={() =>
                sendTool("manage_apps_and_utilities", {
                  action: "launch_app",
                  app_key: item.key,
                })
              }
            />
          ))}
        </View>
      </GlassCard>

      {/* Card 4: 2-Way Native Clipboard Sync */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<ClipboardIcon size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Clipboard 2 chiều (ĐT ↔ Laptop)"
        />
        <TextInput
          value={clipboardText}
          onChangeText={setClipboardText}
          multiline
          placeholder="Dán link hoặc đoạn văn bản vào đây để gửi sang Laptop, hoặc bấm Lấy từ Laptop..."
          placeholderTextColor={pal.muted}
          style={[
            styles.textarea,
            { backgroundColor: pal.inputBg, borderColor: pal.cardBorder, color: pal.ink },
          ]}
        />
        <View style={styles.row2}>
          <PillButton
            pal={pal}
            style={styles.flex1}
            label="Lấy từ Laptop"
            onPress={() => syncClipboard("pull")}
          />
          <PillButton
            pal={pal}
            style={styles.flex1}
            primary
            label="Gửi lên Laptop"
            onPress={() => syncClipboard("push", clipboardText)}
          />
        </View>
      </GlassCard>

      {/* Card 5: Live AI Coding Agents */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Bot size={16} color={pal.muted} strokeWidth={1.85} />}
          title="AI Coding Agents trên Laptop"
          right={<LiveChip pal={pal} label={`${liveAgents.length} chạy`} tone="emerald" />}
        />
        {liveAgents.length === 0 ? (
          <Text style={[styles.emptyTxt, { color: pal.muted, textAlign: "left", paddingVertical: 4 }]}>
            Chưa phát hiện Antigravity / Claude Code / Codex / Cursor đang chạy.
          </Text>
        ) : (
          <View style={styles.appList}>
            {liveAgents.map((a) => (
              <View
                key={`${a.name}-${a.pid}`}
                style={[styles.appRow, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}
              >
                <View style={styles.appLeft}>
                  <View style={[styles.appDot, { backgroundColor: pal.emerald }]} />
                  <View style={styles.appText}>
                    <Text style={[styles.appTitle, { color: pal.ink }]}>{a.name}</Text>
                    <Text style={[styles.appSub, { color: pal.muted }]}>
                      PID {a.pid} · {a.ram_mb} MB RAM · {Math.max(1, Math.floor(a.uptime_secs / 60))}p
                    </Text>
                  </View>
                </View>
                <PillButton
                  pal={pal}
                  small
                  label="Mở"
                  onPress={() =>
                    sendTool("manage_apps_and_utilities", { action: "focus_app", pid: a.pid })
                  }
                />
              </View>
            ))}
          </View>
        )}
      </GlassCard>
    </View>
  );
}

const styles = StyleSheet.create({
  rowCenter: { flexDirection: "row", alignItems: "center", gap: 6 },
  expandBtn: {
    width: 34,
    height: 32,
    borderRadius: 9,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  peekBox: {
    width: "100%",
    aspectRatio: 16 / 9,
    borderRadius: 12,
    borderWidth: 1,
    overflow: "hidden",
    justifyContent: "center",
    alignItems: "center",
  },
  peekImg: { width: "100%", height: "100%" },
  peekBadgeTop: {
    position: "absolute",
    top: 7,
    left: 7,
    paddingHorizontal: 8,
    paddingVertical: 3,
    borderRadius: 999,
    backgroundColor: "rgba(5, 8, 16, 0.74)",
    borderWidth: 1,
    borderColor: "rgba(255,255,255,0.14)",
  },
  peekBadgeBot: {
    position: "absolute",
    bottom: 7,
    right: 7,
    flexDirection: "row",
    alignItems: "center",
    gap: 4,
    paddingHorizontal: 8,
    paddingVertical: 3,
    borderRadius: 999,
    backgroundColor: "rgba(5, 8, 16, 0.76)",
    borderWidth: 1,
    borderColor: "rgba(56, 189, 248, 0.35)",
  },
  peekBadgeTxt: { color: "#f8fafc", fontSize: 10, fontWeight: "700" },
  peekPlaceholder: { alignItems: "center", paddingHorizontal: 18, gap: 8 },
  placeholderTxt: { fontSize: 12.5, textAlign: "center", lineHeight: 18 },
  input: {
    minHeight: 44,
    borderRadius: 11,
    borderWidth: 1,
    paddingHorizontal: 12,
    fontSize: 14,
    marginBottom: 10,
  },
  emptyTxt: { fontSize: 12.5, textAlign: "center", paddingVertical: 14, lineHeight: 18 },
  appList: { gap: 7 },
  appRow: {
    borderRadius: 12,
    borderWidth: 1,
    paddingHorizontal: 10,
    paddingVertical: 9,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 8,
  },
  appLeft: { flexDirection: "row", alignItems: "center", gap: 9, flex: 1, minWidth: 0 },
  appDot: { width: 8, height: 8, borderRadius: 4 },
  appText: { flex: 1, minWidth: 0 },
  appTitle: { fontSize: 13, fontWeight: "700" },
  appSub: { fontSize: 11, marginTop: 1 },
  appActs: { flexDirection: "row", alignItems: "center", gap: 5 },
  actBtn: {
    minWidth: 36,
    height: 36,
    borderRadius: 9,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
    overflow: "hidden",
  },
  confirmTxt: { color: "#ffffff", fontSize: 11, fontWeight: "800" },
  launchWrap: { flexDirection: "row", flexWrap: "wrap", gap: 7 },
  textarea: {
    minHeight: 76,
    borderRadius: 11,
    borderWidth: 1,
    paddingHorizontal: 12,
    paddingVertical: 10,
    fontSize: 13.5,
    textAlignVertical: "top",
    marginBottom: 8,
  },
  row2: { flexDirection: "row", gap: 8 },
  flex1: { flex: 1 },
  lightbox: {
    flex: 1,
    backgroundColor: "rgba(0,0,0,0.95)",
    justifyContent: "center",
    alignItems: "center",
    padding: 14,
  },
  lightboxImg: { width: "100%", height: "78%" },
  lightboxActs: { flexDirection: "row", gap: 10, marginTop: 14 },
});
