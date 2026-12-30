import React, { useMemo, useRef, useState } from "react";
import { PanResponder, Pressable, StyleSheet, Text, View, ViewStyle } from "react-native";
import { MeNotchPalette } from "../theme";
import { AccentTone } from "../types";

export function toneColors(pal: MeNotchPalette, tone: AccentTone) {
  switch (tone) {
    case "sky":
      return { fg: pal.sky, soft: pal.skySoft, bdr: pal.skyBdr };
    case "emerald":
      return { fg: pal.emerald, soft: pal.emeraldSoft, bdr: pal.emeraldBdr };
    case "amber":
      return { fg: pal.amber, soft: pal.amberSoft, bdr: pal.amberBdr };
    case "violet":
      return { fg: pal.violet, soft: pal.violetSoft, bdr: pal.violetBdr };
    case "rose":
      return { fg: pal.rose, soft: pal.roseSoft, bdr: pal.roseBdr };
    default:
      return { fg: pal.inkSoft, soft: pal.pillBg, bdr: pal.cardBorder };
  }
}

export function GlassCard({
  pal,
  children,
  style,
}: {
  pal: MeNotchPalette;
  children: React.ReactNode;
  style?: ViewStyle;
}) {
  return (
    <View
      style={[
        styles.card,
        { backgroundColor: pal.card, borderColor: pal.cardBorder },
        style,
      ]}
    >
      {children}
    </View>
  );
}

export function SectionHeader({
  pal,
  icon,
  title,
  right,
}: {
  pal: MeNotchPalette;
  icon: React.ReactNode;
  title: string;
  right?: React.ReactNode;
}) {
  return (
    <View style={styles.cardHead}>
      <View style={styles.headLeft}>
        {icon}
        <Text style={[styles.cardTitle, { color: pal.muted }]} numberOfLines={1}>
          {title}
        </Text>
      </View>
      {right}
    </View>
  );
}

export function LiveChip({
  pal,
  label,
  tone = "emerald",
}: {
  pal: MeNotchPalette;
  label: string;
  tone?: AccentTone;
}) {
  const c = toneColors(pal, tone);
  return (
    <View style={[styles.chip, { backgroundColor: c.soft, borderColor: c.bdr }]}>
      <Text style={[styles.chipText, { color: c.fg }]}>{label}</Text>
    </View>
  );
}

export function PillButton({
  pal,
  label,
  onPress,
  primary,
  tone = "neutral",
  small,
  disabled,
  icon,
  style,
}: {
  pal: MeNotchPalette;
  label: string;
  onPress: () => void;
  primary?: boolean;
  tone?: AccentTone;
  small?: boolean;
  disabled?: boolean;
  icon?: React.ReactNode;
  style?: ViewStyle;
}) {
  const c = toneColors(pal, tone);
  const bg = primary ? pal.pillActiveBg : tone === "neutral" ? pal.pillBg : c.soft;
  const bdr = primary ? "transparent" : tone === "neutral" ? pal.cardBorder : c.bdr;
  const fg = primary ? pal.pillActiveInk : tone === "neutral" ? pal.ink : c.fg;

  return (
    <Pressable
      onPress={onPress}
      disabled={disabled}
      hitSlop={6}
      accessibilityRole="button"
      accessibilityLabel={label}
      android_ripple={{ color: pal.ripple }}
      style={({ pressed }) => [
        styles.pillBtn,
        small && styles.pillBtnSm,
        { backgroundColor: bg, borderColor: bdr, opacity: disabled ? 0.5 : pressed ? 0.8 : 1 },
        style,
      ]}
    >
      {icon}
      <Text style={[styles.pillText, small && styles.pillTextSm, { color: fg }]} numberOfLines={1}>
        {label}
      </Text>
    </Pressable>
  );
}

export function TileButton({
  pal,
  title,
  subtitle,
  icon,
  tone = "sky",
  active,
  danger,
  stacked,
  onPress,
  style,
}: {
  pal: MeNotchPalette;
  title: string;
  subtitle?: string;
  icon?: React.ReactNode;
  tone?: AccentTone;
  active?: boolean;
  danger?: boolean;
  stacked?: boolean;
  onPress: () => void;
  style?: ViewStyle;
}) {
  const c = toneColors(pal, danger ? "rose" : tone);
  const bg = danger ? pal.roseSoft : active ? c.soft : pal.pillBg;
  const bdr = danger ? pal.roseBdr : active ? c.bdr : pal.cardBorder;

  return (
    <Pressable
      onPress={onPress}
      accessibilityRole="button"
      accessibilityLabel={subtitle ? `${title}, ${subtitle}` : title}
      accessibilityState={{ selected: !!active }}
      android_ripple={{ color: pal.ripple }}
      style={({ pressed }) => [
        styles.tile,
        stacked && styles.tileStacked,
        { backgroundColor: bg, borderColor: bdr, opacity: pressed ? 0.8 : 1 },
        style,
      ]}
    >
      {icon ? (
        <View style={[styles.badge, { backgroundColor: c.soft }]}>{icon}</View>
      ) : null}
      <View style={stacked ? styles.metaCenter : styles.metaLeft}>
        <Text style={[styles.tileTitle, { color: pal.ink }]} numberOfLines={1}>
          {title}
        </Text>
        {subtitle ? (
          <Text
            style={[styles.tileSub, { color: active ? c.fg : pal.muted }]}
            numberOfLines={1}
          >
            {subtitle}
          </Text>
        ) : null}
      </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  card: {
    borderRadius: 16,
    borderWidth: 1,
    padding: 14,
    marginBottom: 12,
  },
  cardHead: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 8,
    marginBottom: 11,
  },
  headLeft: {
    flexDirection: "row",
    alignItems: "center",
    gap: 7,
    flexShrink: 1,
  },
  cardTitle: {
    fontSize: 11.5,
    fontWeight: "700",
    textTransform: "uppercase",
    letterSpacing: 0.6,
  },
  chip: {
    borderRadius: 999,
    borderWidth: 1,
    paddingHorizontal: 8,
    paddingVertical: 2,
  },
  chipText: {
    fontSize: 10.5,
    fontWeight: "700",
    letterSpacing: 0.4,
  },
  pillBtn: {
    minHeight: 40,
    paddingHorizontal: 13,
    borderRadius: 10,
    borderWidth: 1,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 6,
    overflow: "hidden",
  },
  pillBtnSm: {
    minHeight: 34,
    paddingHorizontal: 10,
  },
  pillText: {
    fontSize: 12.5,
    fontWeight: "700",
  },
  pillTextSm: {
    fontSize: 11.5,
  },
  tile: {
    minHeight: 62,
    borderRadius: 13,
    borderWidth: 1,
    paddingHorizontal: 10,
    paddingVertical: 9,
    flexDirection: "row",
    alignItems: "center",
    gap: 9,
    overflow: "hidden",
  },
  tileStacked: {
    flexDirection: "column",
    justifyContent: "center",
    alignItems: "center",
    gap: 5,
    minHeight: 68,
    paddingHorizontal: 6,
  },
  badge: {
    width: 32,
    height: 32,
    borderRadius: 9,
    alignItems: "center",
    justifyContent: "center",
  },
  metaLeft: {
    flex: 1,
    minWidth: 0,
  },
  metaCenter: {
    alignItems: "center",
  },
  tileTitle: {
    fontSize: 12.5,
    fontWeight: "700",
  },
  tileSub: {
    fontSize: 11,
    fontWeight: "500",
    marginTop: 2,
  },
  sliderTouch: {
    height: 36,
    justifyContent: "center",
  },
  sliderTrack: {
    height: 7,
    borderRadius: 999,
    overflow: "hidden",
  },
  sliderFill: {
    height: "100%",
    borderRadius: 999,
  },
  sliderThumb: {
    position: "absolute",
    width: 22,
    height: 22,
    borderRadius: 11,
    backgroundColor: "#ffffff",
    borderWidth: 2.5,
    marginLeft: -11,
    elevation: 4,
  },
});

export function MeNotchSlider({
  value,
  minimumValue = 0,
  maximumValue = 100,
  activeColor,
  trackColor,
  onValueChange,
}: {
  value: number;
  minimumValue?: number;
  maximumValue?: number;
  activeColor: string;
  trackColor: string;
  onValueChange: (val: number) => void;
}) {
  const [width, setWidth] = useState(240);
  const widthRef = useRef(240);
  const cbRef = useRef(onValueChange);
  cbRef.current = onValueChange;

  const updateFromX = (x: number) => {
    const w = Math.max(widthRef.current, 1);
    const ratio = Math.max(0, Math.min(1, x / w));
    const next = Math.round(minimumValue + ratio * (maximumValue - minimumValue));
    cbRef.current(next);
  };

  const pan = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: () => true,
        onPanResponderGrant: (e) => updateFromX(e.nativeEvent.locationX),
        onPanResponderMove: (e) => updateFromX(e.nativeEvent.locationX),
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [minimumValue, maximumValue]
  );

  const clamped = Math.max(minimumValue, Math.min(maximumValue, value));
  const pct = ((clamped - minimumValue) / Math.max(maximumValue - minimumValue, 1)) * 100;
  const thumbLeft = (pct / 100) * width;

  return (
    <View
      {...pan.panHandlers}
      onLayout={(e) => {
        const w = e.nativeEvent.layout.width;
        if (w > 0) {
          widthRef.current = w;
          setWidth(w);
        }
      }}
      accessibilityRole="adjustable"
      accessibilityValue={{ min: minimumValue, max: maximumValue, now: clamped }}
      style={styles.sliderTouch}
    >
      <View style={[styles.sliderTrack, { backgroundColor: trackColor }]}>
        <View style={[styles.sliderFill, { width: `${pct}%`, backgroundColor: activeColor }]} />
      </View>
      <View
        pointerEvents="none"
        style={[
          styles.sliderThumb,
          { left: Math.max(11, Math.min(width - 11, thumbLeft)), borderColor: activeColor },
        ]}
      />
    </View>
  );
}
