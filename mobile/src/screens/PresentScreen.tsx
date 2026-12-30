import React, { useEffect, useMemo, useRef, useState } from "react";
import { PanResponder, StyleSheet, Text, TextInput, View } from "react-native";
import * as Haptics from "expo-haptics";
import { activateKeepAwakeAsync, deactivateKeepAwake } from "expo-keep-awake";
import {
  ChevronLeft,
  ChevronRight,
  Hand,
  LogOut,
  MousePointer2,
  Play,
  Presentation,
  Square,
} from "lucide-react-native";
import { GlassCard, PillButton, SectionHeader, TileButton } from "../components/UiPrimitives";
import { MeNotchPalette } from "../theme";

interface Props {
  pal: MeNotchPalette;
  sendInput: (action: string, args: Record<string, unknown>) => void;
  sendTool: (tool: string, args: Record<string, unknown>) => void;
  showToast: (msg: string) => void;
}

const WAKE_TAG = "menotch-presenter";

export function PresentScreen({ pal, sendInput, sendTool, showToast }: Props) {
  const [keepAwakeOn, setKeepAwakeOn] = useState(false);
  const [kbText, setKbText] = useState("");
  const lastTouch = useRef<{ x: number; y: number; moved: boolean; ts: number; fingers: number } | null>(null);

  useEffect(() => {
    return () => {
      void deactivateKeepAwake(WAKE_TAG);
    };
  }, []);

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
  };

  const panResponder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: () => true,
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
          const prev = lastTouch.current;
          const t = evt.nativeEvent.touches[0];
          if (!prev || !t) return;
          const now = Date.now();
          if (now - prev.ts < 22) return;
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
        onPanResponderRelease: () => {
          const prev = lastTouch.current;
          if (prev && !prev.moved) {
            void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
            sendInput("mouse_click", { button: prev.fingers >= 2 ? "right" : "left" });
          }
          lastTouch.current = null;
        },
      }),
    [sendInput]
  );

  const sendTyped = () => {
    if (!kbText) return;
    sendInput("type_text", { text: kbText });
    setKbText("");
  };

  return (
    <View>
      {/* Card 1: Slide Presenter & Window Switching */}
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
            onPress={() =>
              sendTool("manage_apps_and_utilities", { action: "shortcut", shortcut: "alt_tab" })
            }
          />
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            label="Desk Trái"
            onPress={() =>
              sendTool("manage_apps_and_utilities", { action: "shortcut", shortcut: "desktop_prev" })
            }
          />
          <PillButton
            pal={pal}
            small
            style={styles.flex1}
            label="Desk Phải"
            onPress={() =>
              sendTool("manage_apps_and_utilities", { action: "shortcut", shortcut: "desktop_next" })
            }
          />
        </View>
      </GlassCard>

      {/* Card 2: Native Touchpad & Virtual Keyboard */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Hand size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Trackpad & Bàn phím ảo"
          right={<Text style={[styles.hintSub, { color: pal.muted }]}>1 ngón: chuột · 2 ngón: cuộn</Text>}
        />

        <View
          {...panResponder.panHandlers}
          style={[
            styles.touchpad,
            { backgroundColor: pal.pillBg, borderColor: pal.skyBdr },
          ]}
        >
          <MousePointer2 size={28} color={pal.sky} strokeWidth={1.85} />
          <Text style={[styles.padTxt, { color: pal.muted }]}>
            Chạm để Click trái · Vuốt để di chuột
          </Text>
        </View>

        <View style={[styles.row, { marginBottom: 10 }]}>
          <PillButton
            pal={pal}
            style={styles.flex1}
            label="Click Trái"
            onPress={() => {
              void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
              sendInput("mouse_click", { button: "left" });
            }}
          />
          <PillButton
            pal={pal}
            style={styles.flex1}
            label="Click Phải"
            onPress={() => {
              void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
              sendInput("mouse_click", { button: "right" });
            }}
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
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", gap: 8 },
  flex1: { flex: 1 },
  bigSlide: { flex: 1, minHeight: 88 },
  hintSub: { fontSize: 11, fontWeight: "500" },
  touchpad: {
    height: 204,
    borderRadius: 14,
    borderWidth: 1.5,
    borderStyle: "dashed",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
    marginBottom: 10,
  },
  padTxt: { fontSize: 12.5, fontWeight: "500" },
  input: {
    flex: 1,
    minHeight: 44,
    borderRadius: 11,
    borderWidth: 1,
    paddingHorizontal: 12,
    fontSize: 14,
  },
});
