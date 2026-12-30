import React, { useEffect, useMemo, useRef, useState } from "react";
import { Image, PanResponder, Pressable, StyleSheet, Text, TextInput, View } from "react-native";
import * as Haptics from "expo-haptics";
import { activateKeepAwakeAsync, deactivateKeepAwake } from "expo-keep-awake";
import {
  ChevronLeft,
  ChevronRight,
  Eye,
  Hand,
  LogOut,
  Maximize2,
  MousePointer2,
  MousePointerClick,
  Play,
  Presentation,
  Radio,
  RefreshCw,
  Square,
} from "lucide-react-native";
import { GlassCard, PillButton, SectionHeader, TileButton } from "../components/UiPrimitives";
import { MeNotchPalette } from "../theme";
import { ScreenPeekFrame } from "../types";

interface Props {
  pal: MeNotchPalette;
  isConnected: boolean;
  isLanMode: boolean;
  screenPeek: ScreenPeekFrame | null;
  requestScreenPeek: (opts?: { width?: number; quality?: number; quiet?: boolean }) => void;
  onOpenFullscreen: () => void;
  sendInput: (action: string, args: Record<string, unknown>) => void;
  sendTool: (tool: string, args: Record<string, unknown>) => void;
  showToast: (msg: string) => void;
  onPadTouchActive?: (active: boolean) => void;
}

const WAKE_TAG = "menotch-presenter";

export function PresentScreen({
  pal,
  isConnected,
  isLanMode,
  screenPeek,
  requestScreenPeek,
  onOpenFullscreen,
  sendInput,
  sendTool,
  showToast,
  onPadTouchActive,
}: Props) {
  const [keepAwakeOn, setKeepAwakeOn] = useState(false);
  const [liveScreenOn, setLiveScreenOn] = useState(true);
  const [directTouch, setDirectTouch] = useState(false);
  const [padLayout, setPadLayout] = useState({ w: 320, h: 180 });
  const [kbText, setKbText] = useState("");
  const lastTouch = useRef<{ x: number; y: number; moved: boolean; ts: number; fingers: number } | null>(
    null
  );

  const directTouchRef = useRef(directTouch);
  directTouchRef.current = directTouch;
  const padLayoutRef = useRef(padLayout);
  padLayoutRef.current = padLayout;

  useEffect(() => {
    return () => {
      void deactivateKeepAwake(WAKE_TAG);
    };
  }, []);

  // Auto-stream crisp live Laptop screen inside the Trackpad while viewing Tab Trình chiếu!
  useEffect(() => {
    if (!isConnected || !liveScreenOn) return;
    requestScreenPeek({
      width: isLanMode ? 1120 : 900,
      quality: isLanMode ? 0.82 : 0.74,
      quiet: true,
    });
    const intervalMs = isLanMode ? 380 : 1100;
    const id = setInterval(() => {
      requestScreenPeek({
        width: isLanMode ? 1120 : 900,
        quality: isLanMode ? 0.82 : 0.74,
        quiet: true,
      });
    }, intervalMs);
    return () => clearInterval(id);
  }, [isConnected, liveScreenOn, isLanMode, requestScreenPeek]);

  const scheduleQuickRefresh = () => {
    if (!liveScreenOn || !isConnected) return;
    setTimeout(() => {
      requestScreenPeek({
        width: isLanMode ? 1120 : 900,
        quality: isLanMode ? 0.82 : 0.74,
        quiet: true,
      });
    }, 120);
  };

  const toggleKeepAwake = async () => {
    if (keepAwakeOn) {
      await deactivateKeepAwake(WAKE_TAG);
      setKeepAwakeOn(false);
      showToast("Đã tắt giữ sáng màn hình điện thoại");
    } else {
      await activateKeepAwakeAsync(WAKE_TAG);
      setKeepAwakeOn(true);
      void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium);
      showToast("Đang giữ sáng màn hình ĐT khi trình chiếu!");
    }
  };

  const pressKey = (key: string) => {
    void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
    sendInput("presenter_key", { key });
    scheduleQuickRefresh();
  };

  const panResponder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: () => true,
        onPanResponderTerminationRequest: () => false,
        onShouldBlockNativeResponder: () => true,
        onPanResponderGrant: (evt) => {
          onPadTouchActive?.(true);
          const t = evt.nativeEvent.touches[0];
          if (!t) return;
          lastTouch.current = {
            x: t.pageX,
            y: t.pageY,
            moved: false,
            ts: Date.now(),
            fingers: evt.nativeEvent.touches.length,
          };
        },
        onPanResponderMove: (evt) => {
          if (directTouchRef.current) return;
          const prev = lastTouch.current;
          const t = evt.nativeEvent.touches[0];
          if (!prev || !t) return;
          const now = Date.now();
          if (now - prev.ts < 20) return;
          const dx = Math.round((t.pageX - prev.x) * 2.2);
          const dy = Math.round((t.pageY - prev.y) * 2.2);
          const fingers = evt.nativeEvent.touches.length;
          if (Math.abs(dx) > 0 || Math.abs(dy) > 0) {
            prev.moved = true;
            if (fingers >= 2) {
              sendInput("mouse_scroll", { delta: -dy * 6 });
            } else {
              sendInput("mouse_move", { dx, dy });
            }
          }
          prev.x = t.pageX;
          prev.y = t.pageY;
          prev.ts = now;
          prev.fingers = Math.max(prev.fingers, fingers);
        },
        onPanResponderRelease: (evt) => {
          onPadTouchActive?.(false);
          const prev = lastTouch.current;
          lastTouch.current = null;
          if (!prev) return;
          if (directTouchRef.current) {
            const { locationX, locationY } = evt.nativeEvent;
            const box = padLayoutRef.current;
            if (box.w > 0 && box.h > 0) {
              const nx = Math.max(0, Math.min(1, locationX / box.w));
              const ny = Math.max(0, Math.min(1, locationY / box.h));
              void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
              sendInput("mouse_click_at", {
                nx,
                ny,
                button: prev.fingers >= 2 ? "right" : "left",
              });
              scheduleQuickRefresh();
            }
            return;
          }
          if (!prev.moved) {
            void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
            sendInput("mouse_click", { button: prev.fingers >= 2 ? "right" : "left" });
          }
          scheduleQuickRefresh();
        },
        onPanResponderTerminate: () => {
          onPadTouchActive?.(false);
          lastTouch.current = null;
        },
      }),
    [sendInput, onPadTouchActive]
  );

  const sendTyped = () => {
    if (!kbText) return;
    sendInput("type_text", { text: kbText });
    setKbText("");
    scheduleQuickRefresh();
  };

  return (
    <View>
      {/* Card 1: Live Screen Trackpad & Virtual Keyboard (Now front & center with Live View!) */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Hand size={16} color={pal.sky} strokeWidth={1.9} />}
          title="Di chuột & Xem màn hình"
          right={
            <View style={styles.headRight}>
              <PillButton
                pal={pal}
                small
                tone={liveScreenOn ? "emerald" : "neutral"}
                icon={
                  <Radio
                    size={12}
                    color={liveScreenOn ? pal.emerald : pal.muted}
                    strokeWidth={2.2}
                  />
                }
                label={liveScreenOn ? "LIVE" : "Ẩn màn"}
                onPress={() => setLiveScreenOn((v) => !v)}
              />
              <Pressable
                onPress={onOpenFullscreen}
                hitSlop={6}
                accessibilityLabel="Xem toàn màn hình HD và điều khiển"
                style={[
                  styles.expandBtn,
                  { backgroundColor: pal.skySoft, borderColor: pal.skyBdr },
                ]}
              >
                <Maximize2 size={14} color={pal.sky} strokeWidth={2.2} />
              </Pressable>
            </View>
          }
        />

        {/* Quick Mode Switch: Trackpad vs Direct Touch vs HD Refresh */}
        <View style={[styles.row, { marginBottom: 8 }]}>
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            tone={!directTouch ? "sky" : "neutral"}
            icon={<Hand size={13} color={!directTouch ? pal.sky : pal.muted} strokeWidth={2} />}
            label="Trackpad"
            onPress={() => setDirectTouch(false)}
          />
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            tone={directTouch ? "emerald" : "neutral"}
            icon={
              <MousePointerClick
                size={13}
                color={directTouch ? pal.emerald : pal.muted}
                strokeWidth={2}
              />
            }
            label="Chạm trực tiếp"
            onPress={() => {
              setDirectTouch(true);
              if (!liveScreenOn) setLiveScreenOn(true);
            }}
          />
          <PillButton
            pal={pal}
            small
            icon={<RefreshCw size={13} color={pal.ink} strokeWidth={2} />}
            label="HD"
            onPress={() => {
              setLiveScreenOn(true);
              requestScreenPeek({ width: 1440, quality: 0.88, quiet: false });
            }}
          />
        </View>

        {/* Live-Screen-Backed Trackpad Canvas */}
        <View
          {...panResponder.panHandlers}
          onLayout={(e) => {
            const { width, height } = e.nativeEvent.layout;
            setPadLayout({ w: width, h: height });
          }}
          style={[
            styles.touchpad,
            {
              backgroundColor: liveScreenOn && screenPeek ? "#000000" : pal.pillBg,
              borderColor: directTouch ? pal.emeraldBdr : pal.skyBdr,
              borderStyle: liveScreenOn && screenPeek ? "solid" : "dashed",
            },
          ]}
        >
          {liveScreenOn && screenPeek ? (
            <>
              <Image
                source={{ uri: screenPeek.dataUri }}
                style={styles.liveImg}
                resizeMode="stretch"
                fadeDuration={0}
              />
              <View pointerEvents="none" style={styles.overlayTopLeft}>
                <View style={[styles.dot, { backgroundColor: pal.emerald }]} />
                <Text style={styles.overlayTxt}>
                  {screenPeek.width}×{screenPeek.height} ·{" "}
                  {directTouch ? "Chạm đâu click đó" : "Vuốt di chuột · 2 ngón cuộn"}
                </Text>
              </View>
            </>
          ) : (
            <View style={styles.emptyPad}>
              {liveScreenOn ? (
                <Eye size={26} color={pal.sky} strokeWidth={1.85} />
              ) : (
                <MousePointer2 size={26} color={pal.sky} strokeWidth={1.85} />
              )}
              <Text style={[styles.padTxt, { color: pal.muted }]}>
                {liveScreenOn
                  ? isConnected
                    ? "Đang tải màn hình Laptop trực tiếp..."
                    : "Kết nối Laptop để xem màn hình trực tiếp & di chuột"
                  : "Chạm để Click trái · Vuốt để di chuột · 2 ngón để cuộn"}
              </Text>
            </View>
          )}
        </View>

        <View style={[styles.row, { marginBottom: 10 }]}>
          <PillButton
            pal={pal}
            style={styles.flex1}
            label="Click Trái"
            onPress={() => {
              void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
              sendInput("mouse_click", { button: "left" });
              scheduleQuickRefresh();
            }}
          />
          <PillButton
            pal={pal}
            style={styles.flex1}
            label="Click Phải"
            onPress={() => {
              void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
              sendInput("mouse_click", { button: "right" });
              scheduleQuickRefresh();
            }}
          />
          <PillButton
            pal={pal}
            tone="sky"
            icon={<Maximize2 size={14} color={pal.sky} strokeWidth={2.1} />}
            label="Phóng to"
            onPress={onOpenFullscreen}
          />
        </View>

        <View style={[styles.row, { marginBottom: 8 }]}>
          <TextInput
            value={kbText}
            onChangeText={setKbText}
            onSubmitEditing={sendTyped}
            returnKeyType="send"
            placeholder="Gõ chữ gửi thẳng sang Laptop..."
            placeholderTextColor={pal.muted}
            style={[
              styles.input,
              { backgroundColor: pal.inputBg, borderColor: pal.cardBorder, color: pal.ink },
            ]}
          />
          <PillButton pal={pal} primary label="Gửi" onPress={sendTyped} />
        </View>

        <View style={styles.row}>
          <PillButton pal={pal} small style={styles.flex1} label="Space" onPress={() => pressKey("space")} />
          <PillButton pal={pal} small style={styles.flex1} label="Enter" onPress={() => pressKey("enter")} />
          <PillButton pal={pal} small style={styles.flex1} label="Xóa lùi" onPress={() => pressKey("backspace")} />
        </View>
      </GlassCard>

      {/* Card 2: Slide Presenter & Window Switching */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Presentation size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Trình chiếu Slide"
          right={
            <PillButton
              pal={pal}
              small
              tone={keepAwakeOn ? "emerald" : "neutral"}
              label={keepAwakeOn ? "Đang giữ sáng" : "Giữ sáng ĐT"}
              onPress={() => void toggleKeepAwake()}
            />
          }
        />

        <View style={[styles.row, { marginBottom: 8 }]}>
          <TileButton
            pal={pal}
            style={styles.bigSlide}
            stacked
            title="Slide trước"
            tone="neutral"
            icon={<ChevronLeft size={22} color={pal.ink} strokeWidth={2.2} />}
            onPress={() => pressKey("prev")}
          />
          <TileButton
            pal={pal}
            style={styles.bigSlide}
            stacked
            active
            title="Slide sau"
            tone="sky"
            icon={<ChevronRight size={22} color={pal.sky} strokeWidth={2.2} />}
            onPress={() => pressKey("next")}
          />
        </View>

        <View style={[styles.row, { marginBottom: 8 }]}>
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            title="Bắt đầu F5"
            tone="emerald"
            icon={<Play size={16} color={pal.emerald} strokeWidth={2} />}
            onPress={() => pressKey("f5")}
          />
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            title="Màn đen"
            tone="neutral"
            icon={<Square size={16} color={pal.inkSoft} strokeWidth={2} />}
            onPress={() => pressKey("b")}
          />
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            title="Thoát Esc"
            tone="rose"
            icon={<LogOut size={16} color={pal.rose} strokeWidth={2} />}
            onPress={() => pressKey("esc")}
          />
        </View>

        <View style={styles.row}>
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            label="Alt+Tab"
            onPress={() => {
              sendTool("manage_apps_and_utilities", { action: "shortcut", shortcut: "alt_tab" });
              scheduleQuickRefresh();
            }}
          />
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            label="Desk Trái"
            onPress={() => {
              sendTool("manage_apps_and_utilities", { action: "shortcut", shortcut: "desktop_prev" });
              scheduleQuickRefresh();
            }}
          />
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            label="Desk Phải"
            onPress={() => {
              sendTool("manage_apps_and_utilities", { action: "shortcut", shortcut: "desktop_next" });
              scheduleQuickRefresh();
            }}
          />
        </View>
      </GlassCard>
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", gap: 8 },
  flex1: { flex: 1 },
  bigSlide: { flex: 1, minHeight: 84 },
  headRight: { flexDirection: "row", alignItems: "center", gap: 6 },
  expandBtn: {
    width: 34,
    height: 32,
    borderRadius: 9,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  touchpad: {
    width: "100%",
    aspectRatio: 16 / 9,
    minHeight: 186,
    borderRadius: 13,
    borderWidth: 1.5,
    overflow: "hidden",
    justifyContent: "center",
    alignItems: "center",
    marginBottom: 10,
  },
  liveImg: {
    width: "100%",
    height: "100%",
  },
  overlayTopLeft: {
    position: "absolute",
    top: 7,
    left: 7,
    flexDirection: "row",
    alignItems: "center",
    gap: 5,
    paddingHorizontal: 8,
    paddingVertical: 3,
    borderRadius: 999,
    backgroundColor: "rgba(5, 8, 16, 0.72)",
    borderWidth: 1,
    borderColor: "rgba(255,255,255,0.14)",
  },
  dot: { width: 6, height: 6, borderRadius: 3 },
  overlayTxt: { color: "#f8fafc", fontSize: 10, fontWeight: "700" },
  emptyPad: {
    alignItems: "center",
    justifyContent: "center",
    paddingHorizontal: 18,
    gap: 8,
  },
  padTxt: { fontSize: 12.2, fontWeight: "500", textAlign: "center", lineHeight: 17 },
  input: {
    flex: 1,
    minHeight: 44,
    borderRadius: 11,
    borderWidth: 1,
    paddingHorizontal: 12,
    fontSize: 14,
  },
});
