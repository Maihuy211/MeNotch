import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  Dimensions,
  Image,
  Modal,
  PanResponder,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from "react-native";
import * as Haptics from "expo-haptics";
import {
  ChevronDown,
  ChevronUp,
  Hand,
  Keyboard,
  MousePointerClick,
  Radio,
  RefreshCw,
  RotateCw,
  Send,
  X,
  ZoomIn,
} from "lucide-react-native";
import { MeNotchPalette } from "../theme";
import { ScreenPeekFrame } from "../types";
import { PillButton } from "./UiPrimitives";

interface Props {
  visible: boolean;
  pal: MeNotchPalette;
  isConnected: boolean;
  isLanMode: boolean;
  screenPeek: ScreenPeekFrame | null;
  requestScreenPeek: (opts?: { width?: number; quality?: number; quiet?: boolean }) => void;
  sendInput: (action: string, args: Record<string, unknown>) => void;
  onClose: () => void;
}

type ControlMode = "trackpad" | "touch" | "pan";

export function LiveScreenModal({
  visible,
  pal,
  isConnected,
  isLanMode,
  screenPeek,
  requestScreenPeek,
  sendInput,
  onClose,
}: Props) {
  const [liveOn, setLiveOn] = useState(true);
  const [mode, setMode] = useState<ControlMode>("trackpad");
  const [zoom, setZoom] = useState<1 | 1.6 | 2.2>(1);
  const [landscape, setLandscape] = useState(false);
  const [kbOpen, setKbOpen] = useState(false);
  const [kbText, setKbText] = useState("");
  const [stageLayout, setStageLayout] = useState({ w: 360, h: 520 });

  const lastTouch = useRef<{ x: number; y: number; moved: boolean; ts: number; fingers: number } | null>(
    null
  );
  const modeRef = useRef<ControlMode>(mode);
  modeRef.current = mode;
  const landscapeRef = useRef<boolean>(landscape);
  landscapeRef.current = landscape;

  // Trigger an instant HD frame when opened, and stream smoothly while liveOn is enabled
  useEffect(() => {
    if (!visible || !isConnected) return;
    requestScreenPeek({ width: 1440, quality: 0.88, quiet: true });
    if (!liveOn) return;
    const intervalMs = isLanMode ? 340 : 950;
    const id = setInterval(() => {
      requestScreenPeek({
        width: isLanMode ? 1280 : 960,
        quality: isLanMode ? 0.83 : 0.75,
        quiet: true,
      });
    }, intervalMs);
    return () => clearInterval(id);
  }, [visible, isConnected, liveOn, isLanMode, requestScreenPeek]);

  const aspect = useMemo(() => {
    if (screenPeek && screenPeek.width > 0 && screenPeek.height > 0) {
      return screenPeek.width / screenPeek.height;
    }
    return 16 / 9;
  }, [screenPeek]);

  // Compute exact displayed image rectangle in portrait or rotated-90-deg landscape mode
  const imgDims = useMemo(() => {
    const win = Dimensions.get("window");
    const availW = Math.max(stageLayout.w || win.width, 280);
    const availH = Math.max(stageLayout.h || win.height - 170, 260);
    if (!landscape) {
      let w = availW;
      let h = w / aspect;
      if (h > availH) {
        h = availH;
        w = h * aspect;
      }
      return { w: Math.round(w * zoom), h: Math.round(h * zoom) };
    } else {
      // Rotated 90deg clockwise: visual width fits availH, visual height fits availW
      let w = availH;
      let h = w / aspect;
      if (h > availW) {
        h = availW;
        w = h * aspect;
      }
      return { w: Math.round(w * zoom), h: Math.round(h * zoom) };
    }
  }, [stageLayout.w, stageLayout.h, aspect, zoom, landscape]);

  const imgDimsRef = useRef(imgDims);
  imgDimsRef.current = imgDims;

  const scheduleFreshFrame = () => {
    setTimeout(() => {
      requestScreenPeek({ width: 1280, quality: 0.84, quiet: true });
    }, 130);
  };

  const panResponder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => modeRef.current !== "pan",
        onMoveShouldSetPanResponder: () => modeRef.current !== "pan",
        onPanResponderGrant: (evt) => {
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
          if (modeRef.current === "touch") return;
          const prev = lastTouch.current;
          const t = evt.nativeEvent.touches[0];
          if (!prev || !t) return;
          const now = Date.now();
          if (now - prev.ts < 20) return;
          const rawDx = t.pageX - prev.x;
          const rawDy = t.pageY - prev.y;
          // Remap swipe direction when screen is rotated 90deg clockwise
          const dx = Math.round((landscapeRef.current ? rawDy : rawDx) * 2.1);
          const dy = Math.round((landscapeRef.current ? -rawDx : rawDy) * 2.1);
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
          const prev = lastTouch.current;
          lastTouch.current = null;
          if (!prev) return;
          if (modeRef.current === "touch") {
            const { locationX, locationY } = evt.nativeEvent;
            const dims = imgDimsRef.current;
            if (dims.w > 0 && dims.h > 0) {
              const nx = Math.max(0, Math.min(1, locationX / dims.w));
              const ny = Math.max(0, Math.min(1, locationY / dims.h));
              void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
              sendInput("mouse_click_at", {
                nx,
                ny,
                button: prev.fingers >= 2 ? "right" : "left",
              });
              scheduleFreshFrame();
            }
          } else if (!prev.moved) {
            void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
            sendInput("mouse_click", { button: prev.fingers >= 2 ? "right" : "left" });
            scheduleFreshFrame();
          } else {
            scheduleFreshFrame();
          }
        },
      }),
    [sendInput]
  );

  const cycleZoom = () => {
    setZoom((z) => {
      const next = z === 1 ? 1.6 : z === 1.6 ? 2.2 : 1;
      if (next > 1 && mode !== "pan") setMode("pan");
      if (next === 1 && mode === "pan") setMode("trackpad");
      return next;
    });
  };

  const sendTyped = () => {
    if (!kbText) return;
    sendInput("type_text", { text: kbText });
    setKbText("");
    scheduleFreshFrame();
  };

  const screenSurface = (
    <View
      {...(mode !== "pan" ? panResponder.panHandlers : {})}
      style={[
        styles.imgFrame,
        {
          width: imgDims.w,
          height: imgDims.h,
          borderColor: liveOn ? pal.skyBdr : pal.cardBorder,
        },
      ]}
    >
      {screenPeek ? (
        <Image
          source={{ uri: screenPeek.dataUri }}
          style={{ width: imgDims.w, height: imgDims.h }}
          resizeMode="stretch"
          fadeDuration={0}
        />
      ) : (
        <Text style={styles.loadingTxt}>Đang tải màn hình Laptop HD...</Text>
      )}
    </View>
  );

  return (
    <Modal visible={visible} animationType="fade" statusBarTranslucent onRequestClose={onClose}>
      <View style={styles.root}>
        {/* Top Toolbar */}
        <View style={[styles.topBar, { borderBottomColor: "rgba(255,255,255,0.1)" }]}>
          <View style={styles.topLeft}>
            <View style={[styles.liveDot, { backgroundColor: liveOn ? pal.emerald : pal.muted }]} />
            <Text style={styles.resTxt} numberOfLines={1}>
              {screenPeek ? `${screenPeek.width}×${screenPeek.height}` : "HD"}
              {liveOn ? " · LIVE" : ""}
            </Text>
          </View>

          <View style={styles.topActs}>
            <Pressable
              onPress={() => setLiveOn((v) => !v)}
              style={[
                styles.toolChip,
                liveOn && { backgroundColor: "rgba(16,185,129,0.22)", borderColor: pal.emeraldBdr },
              ]}
            >
              <Radio size={13} color={liveOn ? pal.emerald : "#cbd5e1"} strokeWidth={2.2} />
              <Text style={[styles.toolChipTxt, { color: liveOn ? pal.emerald : "#e2e8f0" }]}>
                LIVE
              </Text>
            </Pressable>

            <Pressable
              onPress={() => requestScreenPeek({ width: 1440, quality: 0.9, quiet: false })}
              style={styles.toolChip}
            >
              <RefreshCw size={13} color={pal.sky} strokeWidth={2.2} />
              <Text style={[styles.toolChipTxt, { color: pal.sky }]}>HD</Text>
            </Pressable>

            <Pressable onPress={cycleZoom} style={styles.toolChip}>
              <ZoomIn size={13} color="#e2e8f0" strokeWidth={2.1} />
              <Text style={styles.toolChipTxt}>{zoom}×</Text>
            </Pressable>

            <Pressable
              onPress={() => setLandscape((v) => !v)}
              style={[
                styles.toolChip,
                landscape && { backgroundColor: "rgba(56,189,248,0.2)", borderColor: pal.skyBdr },
              ]}
            >
              <RotateCw size={13} color={landscape ? pal.sky : "#e2e8f0"} strokeWidth={2.1} />
              <Text style={[styles.toolChipTxt, { color: landscape ? pal.sky : "#e2e8f0" }]}>
                Xoay
              </Text>
            </Pressable>

            <Pressable onPress={onClose} style={[styles.toolChip, styles.closeChip]}>
              <X size={15} color="#fda4af" strokeWidth={2.4} />
            </Pressable>
          </View>
        </View>

        {/* Main Screen Stage */}
        <View
          style={styles.stage}
          onLayout={(e) => {
            const { width, height } = e.nativeEvent.layout;
            setStageLayout({ w: width, h: height });
          }}
        >
          {mode === "pan" ? (
            <ScrollView
              horizontal
              showsHorizontalScrollIndicator={false}
              contentContainerStyle={styles.panCenter}
            >
              <ScrollView
                showsVerticalScrollIndicator={false}
                contentContainerStyle={styles.panCenter}
              >
                <View style={landscape ? { transform: [{ rotate: "90deg" }] } : undefined}>
                  {screenSurface}
                </View>
              </ScrollView>
            </ScrollView>
          ) : (
            <View
              style={[
                styles.stageCenter,
                landscape ? { transform: [{ rotate: "90deg" }] } : undefined,
              ]}
            >
              {screenSurface}
            </View>
          )}
        </View>

        {/* Inline Keyboard Bar (Optional) */}
        {kbOpen ? (
          <View style={styles.kbBar}>
            <TextInput
              value={kbText}
              onChangeText={setKbText}
              onSubmitEditing={sendTyped}
              placeholder="Gõ chữ gửi thẳng sang Laptop..."
              placeholderTextColor="#94a3b8"
              style={styles.kbInput}
              returnKeyType="send"
              autoFocus
            />
            <Pressable onPress={sendTyped} style={[styles.kbSend, { backgroundColor: pal.sky }]}>
              <Send size={15} color="#050810" strokeWidth={2.2} />
            </Pressable>
          </View>
        ) : null}

        {/* Bottom Mode & Click Controls */}
        <View style={styles.bottomBar}>
          <View style={styles.modeRow}>
            <Pressable
              onPress={() => {
                setZoom(1);
                setMode("trackpad");
              }}
              style={[
                styles.modeBtn,
                mode === "trackpad" && { backgroundColor: pal.skySoft, borderColor: pal.skyBdr },
              ]}
            >
              <Hand size={13} color={mode === "trackpad" ? pal.sky : "#cbd5e1"} strokeWidth={2} />
              <Text style={[styles.modeTxt, { color: mode === "trackpad" ? pal.sky : "#cbd5e1" }]}>
                Trackpad
              </Text>
            </Pressable>
            <Pressable
              onPress={() => {
                setZoom(1);
                setMode("touch");
              }}
              style={[
                styles.modeBtn,
                mode === "touch" && {
                  backgroundColor: pal.emeraldSoft,
                  borderColor: pal.emeraldBdr,
                },
              ]}
            >
              <MousePointerClick
                size={13}
                color={mode === "touch" ? pal.emerald : "#cbd5e1"}
                strokeWidth={2}
              />
              <Text style={[styles.modeTxt, { color: mode === "touch" ? pal.emerald : "#cbd5e1" }]}>
                Chạm trực tiếp
              </Text>
            </Pressable>
            <Pressable
              onPress={() => {
                if (zoom === 1) setZoom(1.6);
                setMode("pan");
              }}
              style={[
                styles.modeBtn,
                mode === "pan" && { backgroundColor: pal.amberSoft, borderColor: pal.amberBdr },
              ]}
            >
              <ZoomIn size={13} color={mode === "pan" ? pal.amber : "#cbd5e1"} strokeWidth={2} />
              <Text style={[styles.modeTxt, { color: mode === "pan" ? pal.amber : "#cbd5e1" }]}>
                Kéo xem ({zoom}×)
              </Text>
            </Pressable>
          </View>

          <View style={styles.actRow}>
            <PillButton
              pal={pal}
              small
              style={styles.flex1}
              label="Click Trái"
              onPress={() => {
                void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
                sendInput("mouse_click", { button: "left" });
                scheduleFreshFrame();
              }}
            />
            <PillButton
              pal={pal}
              small
              style={styles.flex1}
              label="Click Phải"
              onPress={() => {
                void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
                sendInput("mouse_click", { button: "right" });
                scheduleFreshFrame();
              }}
            />
            <Pressable
              onPress={() => {
                sendInput("mouse_scroll", { delta: 240 });
                scheduleFreshFrame();
              }}
              style={styles.iconSquare}
            >
              <ChevronUp size={16} color="#e2e8f0" strokeWidth={2.2} />
            </Pressable>
            <Pressable
              onPress={() => {
                sendInput("mouse_scroll", { delta: -240 });
                scheduleFreshFrame();
              }}
              style={styles.iconSquare}
            >
              <ChevronDown size={16} color="#e2e8f0" strokeWidth={2.2} />
            </Pressable>
            <Pressable
              onPress={() => setKbOpen((v) => !v)}
              style={[
                styles.iconSquare,
                kbOpen && { backgroundColor: pal.skySoft, borderColor: pal.skyBdr },
              ]}
            >
              <Keyboard size={16} color={kbOpen ? pal.sky : "#e2e8f0"} strokeWidth={2} />
            </Pressable>
          </View>
        </View>
      </View>
    </Modal>
  );
}

const styles = StyleSheet.create({
  root: {
    flex: 1,
    backgroundColor: "#03050a",
    paddingTop: 34,
    paddingBottom: 14,
  },
  topBar: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    paddingHorizontal: 12,
    paddingBottom: 10,
    borderBottomWidth: 1,
    gap: 6,
  },
  topLeft: { flexDirection: "row", alignItems: "center", gap: 6, flexShrink: 1 },
  liveDot: { width: 7, height: 7, borderRadius: 4 },
  resTxt: { color: "#e2e8f0", fontSize: 11.5, fontWeight: "700" },
  topActs: { flexDirection: "row", alignItems: "center", gap: 6 },
  toolChip: {
    flexDirection: "row",
    alignItems: "center",
    gap: 4,
    paddingHorizontal: 9,
    paddingVertical: 6,
    borderRadius: 9,
    backgroundColor: "rgba(255,255,255,0.08)",
    borderWidth: 1,
    borderColor: "rgba(255,255,255,0.12)",
  },
  closeChip: {
    backgroundColor: "rgba(244,63,94,0.16)",
    borderColor: "rgba(244,63,94,0.45)",
    paddingHorizontal: 8,
  },
  toolChipTxt: { color: "#e2e8f0", fontSize: 11.5, fontWeight: "700" },
  stage: {
    flex: 1,
    justifyContent: "center",
    alignItems: "center",
    overflow: "hidden",
  },
  stageCenter: {
    justifyContent: "center",
    alignItems: "center",
  },
  panCenter: {
    flexGrow: 1,
    justifyContent: "center",
    alignItems: "center",
  },
  imgFrame: {
    backgroundColor: "#000",
    borderWidth: 1,
    borderRadius: 8,
    overflow: "hidden",
    justifyContent: "center",
    alignItems: "center",
  },
  loadingTxt: { color: "#94a3b8", fontSize: 13, fontWeight: "600" },
  kbBar: {
    flexDirection: "row",
    gap: 8,
    paddingHorizontal: 12,
    paddingVertical: 8,
    backgroundColor: "#0b101d",
    borderTopWidth: 1,
    borderTopColor: "rgba(255,255,255,0.1)",
  },
  kbInput: {
    flex: 1,
    height: 40,
    borderRadius: 10,
    backgroundColor: "rgba(255,255,255,0.07)",
    borderWidth: 1,
    borderColor: "rgba(255,255,255,0.14)",
    color: "#f8fafc",
    paddingHorizontal: 12,
    fontSize: 13.5,
  },
  kbSend: {
    width: 42,
    height: 40,
    borderRadius: 10,
    alignItems: "center",
    justifyContent: "center",
  },
  bottomBar: {
    paddingHorizontal: 12,
    paddingTop: 10,
    gap: 8,
    borderTopWidth: 1,
    borderTopColor: "rgba(255,255,255,0.09)",
  },
  modeRow: { flexDirection: "row", gap: 6 },
  modeBtn: {
    flex: 1,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 5,
    paddingVertical: 7,
    borderRadius: 10,
    backgroundColor: "rgba(255,255,255,0.06)",
    borderWidth: 1,
    borderColor: "rgba(255,255,255,0.1)",
  },
  modeTxt: { fontSize: 11.5, fontWeight: "700" },
  actRow: { flexDirection: "row", gap: 6, alignItems: "center" },
  flex1: { flex: 1 },
  iconSquare: {
    width: 38,
    height: 36,
    borderRadius: 10,
    backgroundColor: "rgba(255,255,255,0.07)",
    borderWidth: 1,
    borderColor: "rgba(255,255,255,0.12)",
    alignItems: "center",
    justifyContent: "center",
  },
});
