import React, { useEffect, useRef, useState } from "react";
import { ActivityIndicator, Pressable, ScrollView, StyleSheet, Text, View } from "react-native";
import * as ImagePicker from "expo-image-picker";
import {
  Bell,
  BellOff,
  Bluetooth,
  Camera,
  Coffee,
  Headphones,
  Image as ImageIcon,
  Laptop,
  LayoutGrid,
  Lock,
  Mic,
  MicOff,
  Monitor,
  MonitorOff,
  Moon,
  Power,
  QrCode,
  RefreshCw,
  RotateCcw,
  Shield,
  SlidersHorizontal,
  Sun,
  Timer,
  Volume2,
  VolumeX,
  Wifi,
  X,
  Zap,
} from "lucide-react-native";
import {
  GlassCard,
  LiveChip,
  MeNotchSlider,
  PillButton,
  SectionHeader,
  TileButton,
} from "../components/UiPrimitives";
import { MeNotchPalette } from "../theme";
import { DiscoveredLaptop, LaptopSnapshot, WallpaperEntry } from "../types";
import { ConnectionStatus } from "../useRemoteClient";

interface Props {
  pal: MeNotchPalette;
  connectionStatus: ConnectionStatus;
  discoveredLaptops: DiscoveredLaptop[];
  wifiScanning: boolean;
  wifiScanPct: number;
  wifiScanError: string;
  onScanWifi: () => void;
  onSelectLaptop: (laptop: DiscoveredLaptop) => void;
  onOpenQrScanner: () => void;
  snap: LaptopSnapshot;
  wallpapers: WallpaperEntry[];
  sendTool: (tool: string, args: Record<string, unknown>) => void;
  uploadWallpaper: (name: string, base64: string) => void;
  onRequestPowerPin: (action: string, extra: Record<string, unknown>) => void;
  showToast: (msg: string) => void;
}

export function ControlScreen({
  pal,
  connectionStatus,
  discoveredLaptops,
  wifiScanning,
  wifiScanPct,
  wifiScanError,
  onScanWifi,
  onSelectLaptop,
  onOpenQrScanner,
  snap,
  wallpapers,
  sendTool,
  uploadWallpaper,
  onRequestPowerPin,
  showToast,
}: Props) {
  const [localBright, setLocalBright] = useState(snap.brightness_pct);
  const [localVol, setLocalVol] = useState(Math.round(snap.master_volume * 100));
  const bTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const vTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    setLocalBright(snap.brightness_pct);
  }, [snap.brightness_pct]);

  useEffect(() => {
    setLocalVol(Math.round(snap.master_volume * 100));
  }, [snap.master_volume]);

  const pickWallpaper = async () => {
    const perm = await ImagePicker.requestMediaLibraryPermissionsAsync();
    if (!perm.granted) {
      showToast("Cần cấp quyền Thư viện ảnh để chọn hình nền");
      return;
    }
    const res = await ImagePicker.launchImageLibraryAsync({
      mediaTypes: ["images"],
      quality: 0.84,
      base64: true,
    });
    const asset = res.assets?.[0];
    if (res.canceled || !asset || !asset.base64) return;
    uploadWallpaper(asset.fileName || "phone-wall.jpg", asset.base64);
  };

  const cyclePowerMode = () => {
    const next =
      snap.power_mode === "eco"
        ? "balanced"
        : snap.power_mode === "balanced"
          ? "performance"
          : "eco";
    sendTool("control_connectivity_power", { action: "set_power_mode", mode: next });
  };

  const cycleProjection = () => {
    const order = ["internal", "extend", "clone", "external"];
    const next = order[(order.indexOf(snap.projection || "internal") + 1) % order.length];
    sendTool("control_display", { action: "set_projection", mode: next });
  };

  const cycleAudioOutput = () => {
    const outs = snap.audio_outputs || [];
    if (outs.length < 2) {
      showToast("Chỉ có 1 thiết bị đầu ra âm thanh đang hoạt động");
      return;
    }
    const idx = outs.findIndex((o) => o.is_default);
    const next = outs[(idx + 1) % outs.length];
    sendTool("control_audio_media", { action: "set_output", device_id: next.id });
  };

  return (
    <View>
      {/* Wi-Fi Discovery Hero Card (visible whenever not yet connected) */}
      {connectionStatus !== "connected" ? (
        <GlassCard pal={pal} style={{ borderColor: pal.skyBdr }}>
          <SectionHeader
            pal={pal}
            icon={<Wifi size={15} color={pal.sky} strokeWidth={2.2} />}
            title="TÌM LAPTOP TRÊN WI-FI"
            right={
              <PillButton
                pal={pal}
                small
                tone="sky"
                icon={
                  wifiScanning ? (
                    <ActivityIndicator size="small" color={pal.sky} />
                  ) : (
                    <RefreshCw size={13} color={pal.sky} strokeWidth={2.2} />
                  )
                }
                label={wifiScanning ? `Đang quét ${wifiScanPct}%` : "Tìm Wi-Fi"}
                onPress={onScanWifi}
              />
            }
          />

          {discoveredLaptops.length > 0 ? (
            <View style={{ gap: 8, marginBottom: 10 }}>
              {discoveredLaptops.map((lap) => (
                <Pressable
                  key={`${lap.ip}:${lap.port}`}
                  onPress={() => onSelectLaptop(lap)}
                  android_ripple={{ color: pal.ripple }}
                  style={{
                    flexDirection: "row",
                    alignItems: "center",
                    gap: 10,
                    padding: 11,
                    borderRadius: 13,
                    borderWidth: 1,
                    backgroundColor: pal.emeraldSoft,
                    borderColor: pal.emeraldBdr,
                    overflow: "hidden",
                  }}
                >
                  <View
                    style={{
                      width: 38,
                      height: 38,
                      borderRadius: 11,
                      backgroundColor: pal.bgElev,
                      borderWidth: 1,
                      borderColor: pal.emeraldBdr,
                      alignItems: "center",
                      justifyContent: "center",
                    }}
                  >
                    <Laptop size={19} color={pal.emerald} strokeWidth={2} />
                  </View>
                  <View style={{ flex: 1 }}>
                    <Text style={{ color: pal.ink, fontSize: 13.5, fontWeight: "800" }} numberOfLines={1}>
                      {lap.host}
                    </Text>
                    <Text style={{ color: pal.muted, fontSize: 11.5, marginTop: 1 }} numberOfLines={1}>
                      {lap.ip}:{lap.port} · Cùng mạng Wi-Fi
                    </Text>
                  </View>
                  <View
                    style={{
                      backgroundColor: pal.emerald,
                      paddingHorizontal: 12,
                      paddingVertical: 7,
                      borderRadius: 999,
                    }}
                  >
                    <Text style={{ color: "#050810", fontSize: 12, fontWeight: "800" }}>
                      Kết nối
                    </Text>
                  </View>
                </Pressable>
              ))}
            </View>
          ) : (
            <Text style={{ color: pal.muted, fontSize: 12.2, lineHeight: 17.5, marginBottom: 10 }}>
              {wifiScanning
                ? `Đang tự động quét mạng Wi-Fi tìm Laptop đang bật MeNotch (${wifiScanPct}%)...`
                : wifiScanError ||
                  "Đảm bảo Laptop và điện thoại chung Wi-Fi, bật 'LAN Wi-Fi' trên MeNotch rồi bấm 'Tìm Wi-Fi'."}
            </Text>
          )}

          <View style={{ flexDirection: "row", gap: 8 }}>
            <PillButton
              pal={pal}
              small
              primary
              style={{ flex: 1 }}
              icon={<QrCode size={14} color={pal.pillActiveInk} strokeWidth={2.2} />}
              label="Quét QR ghép đôi (4G / LAN)"
              onPress={onOpenQrScanner}
            />
          </View>
        </GlassCard>
      ) : null}

      {/* Card 1: Display Brightness, Volume & Mic */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<SlidersHorizontal size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Màn hình & Âm thanh"
          right={<LiveChip pal={pal} label="LIVE" tone="emerald" />}
        />

        <View style={[styles.sliderBox, { backgroundColor: pal.pillBg, borderColor: pal.cardBorder }]}>
          <View style={styles.sliderMeta}>
            <View style={styles.rowCenter}>
              <Sun size={17} color={pal.amber} strokeWidth={1.85} />
              <Text style={[styles.sliderLabel, { color: pal.ink }]}>Độ sáng</Text>
            </View>
            <Text style={[styles.sliderVal, { color: pal.amber }]}>{localBright}%</Text>
          </View>
          <MeNotchSlider
            minimumValue={5}
            maximumValue={100}
            value={localBright}
            activeColor={pal.amber}
            trackColor={pal.trackBg}
            onValueChange={(iv) => {
              setLocalBright(iv);
              if (bTimer.current) clearTimeout(bTimer.current);
              bTimer.current = setTimeout(() => {
                sendTool("control_display", { action: "set_brightness", value: iv });
              }, 60);
            }}
          />
        </View>

        <View
          style={[
            styles.sliderBox,
            { backgroundColor: pal.pillBg, borderColor: pal.cardBorder, marginBottom: 0 },
          ]}
        >
          <View style={styles.sliderMeta}>
            <View style={styles.rowCenter}>
              {snap.master_muted ? (
                <VolumeX size={17} color={pal.rose} strokeWidth={1.85} />
              ) : (
                <Volume2 size={17} color={pal.sky} strokeWidth={1.85} />
              )}
              <Text style={[styles.sliderLabel, { color: pal.ink }]}>Loa & Mic</Text>
            </View>
            <View style={styles.rowCenter}>
              <Text style={[styles.sliderVal, { color: pal.sky, marginRight: 4 }]}>
                {localVol}%
              </Text>
              <PillButton
                pal={pal}
                small
                label={snap.master_muted ? "Bật loa" : "Tắt loa"}
                tone={snap.master_muted ? "rose" : "neutral"}
                onPress={() => sendTool("control_audio_media", { action: "toggle_mute" })}
              />
              <PillButton
                pal={pal}
                small
                label={snap.mic_muted ? "Bật Mic" : "Mic"}
                tone={snap.mic_muted ? "amber" : "neutral"}
                icon={
                  snap.mic_muted ? (
                    <MicOff size={13} color={pal.amber} strokeWidth={2} />
                  ) : (
                    <Mic size={13} color={pal.inkSoft} strokeWidth={2} />
                  )
                }
                onPress={() => sendTool("control_audio_media", { action: "toggle_mic_mute" })}
              />
            </View>
          </View>
          <MeNotchSlider
            minimumValue={0}
            maximumValue={100}
            value={localVol}
            activeColor={pal.sky}
            trackColor={pal.trackBg}
            onValueChange={(iv) => {
              setLocalVol(iv);
              if (vTimer.current) clearTimeout(vTimer.current);
              vTimer.current = setTimeout(() => {
                sendTool("control_audio_media", { action: "set_volume", value: iv });
              }, 60);
            }}
          />
        </View>
      </GlassCard>

      {/* Card 2: Desktop Wallpaper Studio */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<ImageIcon size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Hình nền Desktop"
          right={
            <View style={styles.rowCenter}>
              <PillButton
                pal={pal}
                small
                label="Hoàn tác"
                icon={<RotateCcw size={13} color={pal.ink} strokeWidth={1.9} />}
                onPress={() => sendTool("control_wallpaper", { action: "undo_wallpaper" })}
              />
              <PillButton
                pal={pal}
                small
                primary
                label="+ Ảnh ĐT"
                onPress={() => void pickWallpaper()}
              />
            </View>
          }
        />
        {wallpapers.length === 0 ? (
          <Text style={[styles.hintText, { color: pal.muted }]}>
            Quét mã QR trên MeNotch để đồng bộ thư viện hình nền trên Laptop hoặc bấm "+ Ảnh ĐT".
          </Text>
        ) : (
          <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.hStrip}>
            {wallpapers.map((w) => (
              <PillButton
                key={w.path}
                pal={pal}
                label={w.name.length > 20 ? `${w.name.slice(0, 18)}…` : w.name}
                icon={<ImageIcon size={14} color={pal.sky} strokeWidth={1.85} />}
                onPress={() =>
                  sendTool("control_wallpaper", {
                    action: "set_wallpaper",
                    path: w.path,
                    fit: "fill",
                  })
                }
              />
            ))}
          </ScrollView>
        )}
      </GlassCard>

      {/* Card 3: 8 Hardware Control Tiles */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Monitor size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Giao diện & Phần cứng"
        />
        <View style={styles.grid2}>
          <TileButton
            pal={pal}
            style={styles.half}
            title="Wi-Fi"
            subtitle={snap.wifi_on === true ? "Đang bật" : snap.wifi_on === false ? "Đang tắt" : "Chưa nối"}
            tone="emerald"
            active={snap.wifi_on === true}
            icon={<Wifi size={17} color={pal.emerald} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("control_connectivity_power", {
                action: "set_radio",
                radio: "wifi",
                enabled: !snap.wifi_on,
              })
            }
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Bluetooth"
            subtitle={
              snap.bluetooth_on === true ? "Đang bật" : snap.bluetooth_on === false ? "Đang tắt" : "Chưa nối"
            }
            tone="sky"
            active={snap.bluetooth_on === true}
            icon={<Bluetooth size={17} color={pal.sky} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("control_connectivity_power", {
                action: "set_radio",
                radio: "bluetooth",
                enabled: !snap.bluetooth_on,
              })
            }
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Giao diện Win"
            subtitle={snap.windows_dark_mode ? "Chế độ Tối" : "Chế độ Sáng"}
            tone="violet"
            active={snap.windows_dark_mode}
            icon={<Moon size={17} color={pal.violet} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("control_display", {
                action: "set_windows_theme",
                mode: snap.windows_dark_mode ? "light" : "dark",
              })
            }
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Icon Desktop"
            subtitle={snap.desktop_icons_visible ? "Đang hiện" : "Đang ẩn gọn"}
            tone="amber"
            active={snap.desktop_icons_visible}
            icon={<LayoutGrid size={17} color={pal.amber} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("control_display", {
                action: "toggle_desktop_icons",
                visible: !snap.desktop_icons_visible,
              })
            }
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Hiệu năng Pin"
            subtitle={snap.power_mode_label || "Cân bằng"}
            tone="amber"
            active={snap.power_mode === "performance"}
            icon={<Zap size={17} color={pal.amber} strokeWidth={1.85} />}
            onPress={cyclePowerMode}
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Trình chiếu"
            subtitle={snap.projection_label || "Chỉ máy"}
            tone="sky"
            active={snap.projection !== "internal"}
            icon={<Monitor size={17} color={pal.sky} strokeWidth={1.85} />}
            onPress={cycleProjection}
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Ánh sáng ấm"
            subtitle={snap.night_light ? "Lọc ánh xanh" : "Màu chuẩn"}
            tone="amber"
            active={snap.night_light}
            icon={<Sun size={17} color={pal.amber} strokeWidth={1.85} />}
            onPress={() => sendTool("control_focus_modes", { night_light: !snap.night_light })}
          />
          <TileButton
            pal={pal}
            style={styles.half}
            title="Đầu ra Loa"
            subtitle={snap.active_output || "Loa mặc định"}
            tone="emerald"
            icon={<Headphones size={17} color={pal.emerald} strokeWidth={1.85} />}
            onPress={cycleAudioOutput}
          />
        </View>
      </GlassCard>

      {/* Card 4: Quick Utilities, Focus & PIN-Gated Power */}
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Shield size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Tiện ích nhanh & Nguồn"
          right={
            snap.scheduled_label ? (
              <LiveChip pal={pal} label={snap.scheduled_label} tone="amber" />
            ) : undefined
          }
        />

        <View style={[styles.grid2, { marginBottom: 8 }]}>
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Desktop"
            tone="sky"
            icon={<Monitor size={17} color={pal.sky} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("manage_apps_and_utilities", {
                action: "shortcut",
                shortcut: "show_desktop",
              })
            }
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Chụp MH"
            tone="violet"
            icon={<Camera size={17} color={pal.violet} strokeWidth={1.85} />}
            onPress={() => sendTool("manage_apps_and_utilities", { action: "take_screenshot" })}
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Tìm máy"
            tone="amber"
            icon={<Bell size={17} color={pal.amber} strokeWidth={1.85} />}
            onPress={() => sendTool("manage_apps_and_utilities", { action: "find_my_laptop" })}
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="DND"
            tone="amber"
            active={snap.dnd}
            icon={<BellOff size={17} color={pal.amber} strokeWidth={1.85} />}
            onPress={() => sendTool("control_focus_modes", { dnd: !snap.dnd })}
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Khiên ẩn"
            tone="emerald"
            active={snap.stealth_shield}
            icon={<Shield size={17} color={pal.emerald} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("control_focus_modes", { stealth_shield: !snap.stealth_shield })
            }
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Giữ sáng"
            tone="amber"
            active={snap.keep_awake}
            icon={<Coffee size={17} color={pal.amber} strokeWidth={1.85} />}
            onPress={() => sendTool("control_focus_modes", { keep_awake: !snap.keep_awake })}
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Tắt màn"
            tone="sky"
            icon={<MonitorOff size={17} color={pal.sky} strokeWidth={1.85} />}
            onPress={() => sendTool("control_display", { action: "screen_off" })}
          />
          <TileButton
            pal={pal}
            style={styles.quarter}
            stacked
            title="Hủy hẹn"
            tone="neutral"
            icon={<X size={17} color={pal.inkSoft} strokeWidth={1.85} />}
            onPress={() =>
              sendTool("control_connectivity_power", { action: "cancel_shutdown" })
            }
          />
        </View>

        <View style={styles.grid3}>
          <TileButton
            pal={pal}
            style={styles.third}
            stacked
            danger
            title="Khóa máy"
            icon={<Lock size={17} color={pal.rose} strokeWidth={1.85} />}
            onPress={() => onRequestPowerPin("lock_pc", {})}
          />
          <TileButton
            pal={pal}
            style={styles.third}
            stacked
            danger
            title="Ngủ (Sleep)"
            icon={<Power size={17} color={pal.rose} strokeWidth={1.85} />}
            onPress={() => onRequestPowerPin("sleep_pc", {})}
          />
          <TileButton
            pal={pal}
            style={styles.third}
            stacked
            danger
            title="Tắt 30p"
            icon={<Timer size={17} color={pal.rose} strokeWidth={1.85} />}
            onPress={() =>
              onRequestPowerPin("schedule_shutdown", { mode: "shutdown", minutes: 30 })
            }
          />
        </View>
      </GlassCard>
    </View>
  );
}

const styles = StyleSheet.create({
  sliderBox: {
    borderRadius: 13,
    borderWidth: 1,
    paddingHorizontal: 12,
    paddingTop: 10,
    paddingBottom: 6,
    marginBottom: 8,
  },
  sliderMeta: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    marginBottom: 2,
  },
  rowCenter: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
  sliderLabel: {
    fontSize: 13,
    fontWeight: "700",
  },
  sliderVal: {
    fontSize: 13,
    fontWeight: "800",
  },
  hintText: {
    fontSize: 12.5,
    lineHeight: 18,
  },
  hStrip: {
    gap: 8,
    paddingVertical: 2,
  },
  grid2: {
    flexDirection: "row",
    flexWrap: "wrap",
    justifyContent: "space-between",
    gap: 8,
  },
  half: {
    width: "48.6%",
  },
  quarter: {
    width: "23%",
    minWidth: 74,
    flexGrow: 1,
  },
  grid3: {
    flexDirection: "row",
    gap: 8,
  },
  third: {
    flex: 1,
  },
});
