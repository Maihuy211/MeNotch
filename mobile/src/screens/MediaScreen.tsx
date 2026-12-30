import React, { useRef, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import {
  AudioLines,
  Cpu,
  Headphones,
  Music,
  Pause,
  Play,
  SkipBack,
  SkipForward,
  Square,
} from "lucide-react-native";
import { GlassCard, LiveChip, MeNotchSlider, SectionHeader, TileButton } from "../components/UiPrimitives";
import { MeNotchPalette } from "../theme";
import { LaptopSnapshot } from "../types";

interface Props {
  pal: MeNotchPalette;
  snap: LaptopSnapshot;
  sendTool: (tool: string, args: Record<string, unknown>) => void;
}

const AMBIENTS = [
  { key: "off", label: "Tắt" },
  { key: "lofi", label: "Lo-fi" },
  { key: "rain", label: "Mưa" },
  { key: "ocean", label: "Biển" },
  { key: "fire", label: "Lửa" },
  { key: "forest", label: "Rừng" },
  { key: "cafe", label: "Cà phê" },
  { key: "theta", label: "Theta" },
];

export function MediaScreen({ pal, snap, sendTool }: Props) {
  const timers = useRef<Record<string, ReturnType<typeof setTimeout>>>({});
  const [localVols, setLocalVols] = useState<Record<string, number>>({});

  const netDown =
    snap.net_down_kbps !== undefined
      ? snap.net_down_kbps >= 1024
        ? `${(snap.net_down_kbps / 1024).toFixed(1)}M`
        : `${snap.net_down_kbps}K`
      : "--";
  const netUp =
    snap.net_up_kbps !== undefined
      ? snap.net_up_kbps >= 1024
        ? `${(snap.net_up_kbps / 1024).toFixed(1)}M`
        : `${snap.net_up_kbps}K`
      : "--";

  return (
    <View>
      {/* Card 1: Now Playing */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Music size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Đang phát trên Laptop"
          right={<LiveChip pal={pal} label={snap.media_source || "--"} tone="sky" />}
        />

        <View style={[styles.mediaHero, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}>
          <View style={[styles.albumBox, { backgroundColor: pal.skySoft, borderColor: pal.skyBdr }]}>
            <Music size={24} color={pal.sky} strokeWidth={1.85} />
          </View>
          <View style={styles.trackMeta}>
            <Text style={[styles.trackTitle, { color: pal.ink }]} numberOfLines={1}>
              {snap.media_title || "Chưa có nhạc đang phát"}
            </Text>
            <Text style={[styles.trackArtist, { color: pal.muted }]} numberOfLines={1}>
              {snap.media_artist || "Mở Spotify / YouTube trên Laptop"}
            </Text>
          </View>
        </View>

        <View style={styles.row}>
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            title="Trước"
            tone="neutral"
            icon={<SkipBack size={17} color={pal.inkSoft} strokeWidth={1.85} />}
            onPress={() => sendTool("control_audio_media", { action: "media", command: "prev" })}
          />
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            active
            title={snap.media_playing ? "Dừng" : "Phát"}
            tone="sky"
            icon={
              snap.media_playing ? (
                <Pause size={17} color={pal.sky} strokeWidth={2} />
              ) : (
                <Play size={17} color={pal.sky} strokeWidth={2} />
              )
            }
            onPress={() =>
              sendTool("control_audio_media", { action: "media", command: "play_pause" })
            }
          />
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            danger
            title="Tắt nhạc"
            icon={<Square size={16} color={pal.rose} strokeWidth={2} />}
            onPress={() => sendTool("control_audio_media", { action: "media", command: "stop" })}
          />
          <TileButton
            pal={pal}
            style={styles.flex1}
            stacked
            title="Tiếp"
            tone="neutral"
            icon={<SkipForward size={17} color={pal.inkSoft} strokeWidth={1.85} />}
            onPress={() => sendTool("control_audio_media", { action: "media", command: "next" })}
          />
        </View>
      </GlassCard>

      {/* Card 2: Live Per-App WASAPI Audio Mixer */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<AudioLines size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Trộn âm lượng từng ứng dụng"
          right={
            <LiveChip
              pal={pal}
              label={snap.audio_sessions.length ? `${snap.audio_sessions.length} app` : "WASAPI"}
              tone="sky"
            />
          }
        />
        {snap.audio_sessions.length === 0 ? (
          <Text style={[styles.hintTxt, { color: pal.muted }]}>
            Chưa có ứng dụng nào đang phát âm thanh trên Laptop.
          </Text>
        ) : (
          <View style={{ gap: 8 }}>
            {snap.audio_sessions.map((s) => {
              const shownVol = localVols[s.id] ?? s.volume;
              return (
                <View
                  key={s.id}
                  style={[styles.mixerRow, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}
                >
                  <View style={styles.mixerHead}>
                    <Text style={[styles.mixerName, { color: pal.ink }]} numberOfLines={1}>
                      {s.name}
                    </Text>
                    <Text style={[styles.mixerVal, { color: pal.sky }]}>{shownVol}%</Text>
                  </View>
                  <MeNotchSlider
                    minimumValue={0}
                    maximumValue={100}
                    value={shownVol}
                    activeColor={pal.sky}
                    trackColor={pal.trackBg}
                    onValueChange={(iv) => {
                      setLocalVols((prev) => ({ ...prev, [s.id]: iv }));
                      if (timers.current[s.name]) clearTimeout(timers.current[s.name]);
                      timers.current[s.name] = setTimeout(() => {
                        sendTool("control_audio_media", {
                          action: "set_app_volume",
                          app: s.name,
                          value: iv,
                        });
                      }, 60);
                    }}
                  />
                </View>
              );
            })}
          </View>
        )}
      </GlassCard>

      {/* Card 3: Live Laptop Vitals */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Cpu size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Thông số Laptop trực tiếp"
        />
        <View style={styles.grid4}>
          <View style={[styles.vitalBox, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}>
            <Text style={[styles.vitalNum, { color: pal.emerald }]}>
              {snap.battery_percent !== null ? `${snap.battery_percent}%` : "--%"}
            </Text>
            <Text style={[styles.vitalLbl, { color: pal.muted }]}>
              {snap.is_charging ? "Đang sạc" : "Pin"}
            </Text>
          </View>
          <View style={[styles.vitalBox, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}>
            <Text style={[styles.vitalNum, { color: pal.sky }]}>
              {snap.cpu_percent !== null ? `${snap.cpu_percent}%` : "--%"}
            </Text>
            <Text style={[styles.vitalLbl, { color: pal.muted }]}>CPU</Text>
          </View>
          <View style={[styles.vitalBox, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}>
            <Text style={[styles.vitalNum, { color: pal.violet }]}>
              {snap.ram_percent !== null ? `${snap.ram_percent}%` : "--%"}
            </Text>
            <Text style={[styles.vitalLbl, { color: pal.muted }]} numberOfLines={1}>
              {snap.ram_used_gb !== undefined && snap.ram_total_gb
                ? `${snap.ram_used_gb}/${snap.ram_total_gb}G`
                : "RAM"}
            </Text>
          </View>
          <View style={[styles.vitalBox, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}>
            <Text style={[styles.vitalNum, { color: pal.amber }]}>{netDown}</Text>
            <Text style={[styles.vitalLbl, { color: pal.muted }]} numberOfLines={1}>
              ↑ {netUp}/s
            </Text>
          </View>
        </View>
      </GlassCard>

      {/* Card 4: Ambient Sounds */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Headphones size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Âm thanh nền tập trung"
        />
        <View style={styles.ambGrid}>
          {AMBIENTS.map((a) => (
            <TileButton
              key={a.key}
              pal={pal}
              style={styles.ambTile}
              stacked
              tone="sky"
              active={snap.ambient_sound === a.key}
              title={a.label}
              onPress={() => sendTool("control_focus_modes", { ambient_sound: a.key })}
            />
          ))}
        </View>
      </GlassCard>
    </View>
  );
}

const styles = StyleSheet.create({
  mediaHero: {
    flexDirection: "row",
    alignItems: "center",
    gap: 12,
    padding: 10,
    borderRadius: 13,
    borderWidth: 1,
    marginBottom: 10,
  },
  albumBox: {
    width: 52,
    height: 52,
    borderRadius: 12,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  trackMeta: { flex: 1, minWidth: 0 },
  trackTitle: { fontSize: 14.5, fontWeight: "700" },
  trackArtist: { fontSize: 12, marginTop: 2 },
  row: { flexDirection: "row", gap: 8 },
  flex1: { flex: 1 },
  hintTxt: { fontSize: 12.5 },
  mixerRow: {
    borderRadius: 12,
    borderWidth: 1,
    paddingHorizontal: 12,
    paddingTop: 8,
    paddingBottom: 4,
  },
  mixerHead: { flexDirection: "row", justifyContent: "space-between", alignItems: "center" },
  mixerName: { fontSize: 12.5, fontWeight: "700", flex: 1 },
  mixerVal: { fontSize: 12.5, fontWeight: "800" },
  grid4: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
  vitalBox: {
    flex: 1,
    minWidth: "45%",
    borderRadius: 13,
    borderWidth: 1,
    paddingVertical: 11,
    paddingHorizontal: 8,
    alignItems: "center",
  },
  vitalNum: { fontSize: 18, fontWeight: "800" },
  vitalLbl: { fontSize: 11, fontWeight: "600", marginTop: 2 },
  ambGrid: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
  ambTile: { width: "22.8%", minWidth: 72, minHeight: 48, flexGrow: 1 },
});
