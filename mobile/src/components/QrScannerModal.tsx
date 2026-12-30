import React, { useEffect, useRef, useState } from "react";
import {
  ActivityIndicator,
  Modal,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from "react-native";
import { CameraView, useCameraPermissions } from "expo-camera";
import { Laptop, QrCode, RefreshCw, Wifi } from "lucide-react-native";
import { MeNotchPalette } from "../theme";
import { DiscoveredLaptop, RemoteConfig } from "../types";
import { PillButton } from "./UiPrimitives";

interface Props {
  visible: boolean;
  autoCamera: boolean;
  pal: MeNotchPalette;
  statusText: string;
  cfg: RemoteConfig;
  discoveredLaptops: DiscoveredLaptop[];
  wifiScanning: boolean;
  wifiScanPct: number;
  wifiScanError: string;
  onScanWifi: () => void;
  onSelectLaptop: (laptop: DiscoveredLaptop) => Promise<boolean>;
  onClose: () => void;
  onScanUrl: (rawUrl: string) => Promise<boolean>;
  onReconnect: () => void;
  onForget: () => void;
}

export function QrScannerModal({
  visible,
  autoCamera,
  pal,
  statusText,
  cfg,
  discoveredLaptops,
  wifiScanning,
  wifiScanPct,
  wifiScanError,
  onScanWifi,
  onSelectLaptop,
  onClose,
  onScanUrl,
  onReconnect,
  onForget,
}: Props) {
  const [permission, requestPermission] = useCameraPermissions();
  const [cameraOpen, setCameraOpen] = useState(false);
  const [manualInput, setManualInput] = useState("");
  const scannedLock = useRef(false);

  useEffect(() => {
    if (visible) {
      scannedLock.current = false;
      if (autoCamera) {
        void openCamera();
      } else {
        setCameraOpen(false);
        if (discoveredLaptops.length === 0 && !wifiScanning) {
          onScanWifi();
        }
      }
    } else {
      setCameraOpen(false);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visible, autoCamera]);

  const openCamera = async () => {
    if (!permission?.granted) {
      const res = await requestPermission();
      if (!res.granted) return;
    }
    scannedLock.current = false;
    setCameraOpen(true);
  };

  const handleBarcodeScanned = async ({ data }: { data: string }) => {
    if (scannedLock.current || !data) return;
    scannedLock.current = true;
    setCameraOpen(false);
    const ok = await onScanUrl(data);
    if (ok) {
      onClose();
    } else {
      scannedLock.current = false;
    }
  };

  const submitManual = async () => {
    const clean = manualInput.trim();
    if (!clean) return;
    const ok = await onScanUrl(clean);
    if (ok) {
      setManualInput("");
      onClose();
    }
  };

  return (
    <Modal visible={visible} transparent animationType="fade" onRequestClose={onClose}>
      <View style={[styles.scrim, { backgroundColor: pal.scrim }]}>
        <View
          style={[
            styles.dialog,
            { backgroundColor: pal.bgElev, borderColor: pal.cardBorder },
          ]}
        >
          <View style={styles.titleRow}>
            <Wifi size={18} color={pal.sky} strokeWidth={2.1} />
            <Text style={[styles.title, { color: pal.ink }]}>
              Kết nối Laptop (Wi-Fi & QR)
            </Text>
          </View>
          <Text style={[styles.desc, { color: pal.muted }]}>
            Trạng thái: {statusText}
            {cfg.lastHost ? ` · ${cfg.lastHost}` : ""}
          </Text>

          <ScrollView
            style={styles.scrollArea}
            contentContainerStyle={styles.scrollContent}
            keyboardShouldPersistTaps="handled"
            showsVerticalScrollIndicator={false}
          >
            {/* Section 1: Automatic Wi-Fi Discovery */}
            <View
              style={[
                styles.sectionBox,
                { backgroundColor: pal.card, borderColor: pal.cardBorder },
              ]}
            >
              <View style={styles.sectionHead}>
                <View style={styles.sectionTitleWrap}>
                  <Wifi size={14} color={pal.emerald} strokeWidth={2.1} />
                  <Text style={[styles.sectionTitle, { color: pal.ink }]}>
                    LAPTOP TRONG CÙNG WI-FI
                  </Text>
                </View>
                <Pressable
                  onPress={onScanWifi}
                  hitSlop={8}
                  style={[
                    styles.miniBtn,
                    { backgroundColor: pal.pillBg, borderColor: pal.cardBorder },
                  ]}
                >
                  {wifiScanning ? (
                    <ActivityIndicator size="small" color={pal.sky} />
                  ) : (
                    <RefreshCw size={13} color={pal.sky} strokeWidth={2.2} />
                  )}
                  <Text style={[styles.miniBtnTxt, { color: pal.sky }]}>
                    {wifiScanning ? `${wifiScanPct}%` : "Tìm lại"}
                  </Text>
                </Pressable>
              </View>

              {discoveredLaptops.length > 0 ? (
                <View style={styles.laptopList}>
                  {discoveredLaptops.map((lap) => (
                    <Pressable
                      key={`${lap.ip}:${lap.port}`}
                      onPress={async () => {
                        const ok = await onSelectLaptop(lap);
                        if (ok) onClose();
                      }}
                      android_ripple={{ color: pal.ripple }}
                      style={[
                        styles.laptopRow,
                        { backgroundColor: pal.emeraldSoft, borderColor: pal.emeraldBdr },
                      ]}
                    >
                      <View
                        style={[
                          styles.laptopIcon,
                          { backgroundColor: pal.bgElev, borderColor: pal.emeraldBdr },
                        ]}
                      >
                        <Laptop size={18} color={pal.emerald} strokeWidth={2} />
                      </View>
                      <View style={styles.laptopMeta}>
                        <Text style={[styles.laptopName, { color: pal.ink }]} numberOfLines={1}>
                          {lap.host}
                        </Text>
                        <Text style={[styles.laptopSub, { color: pal.muted }]} numberOfLines={1}>
                          {lap.ip}:{lap.port} · MeNotch v{lap.version}
                        </Text>
                      </View>
                      <View
                        style={[
                          styles.connectBadge,
                          { backgroundColor: pal.emerald },
                        ]}
                      >
                        <Text style={styles.connectBadgeTxt}>Kết nối</Text>
                      </View>
                    </Pressable>
                  ))}
                </View>
              ) : wifiScanning ? (
                <Text style={[styles.hintTxt, { color: pal.sky }]}>
                  Đang quét mạng Wi-Fi tìm Laptop chạy MeNotch ({wifiScanPct}%)...
                </Text>
              ) : (
                <Text style={[styles.hintTxt, { color: pal.muted }]}>
                  {wifiScanError ||
                    "Bật 'LAN Wi-Fi' trên MeNotch Laptop rồi bấm Tìm lại để tự động kết nối."}
                </Text>
              )}
            </View>

            {/* Section 2: Native Camera QR Scanner (for 4G E2EE or LAN 1-time QR) */}
            {cameraOpen ? (
              <View style={[styles.camBox, { borderColor: pal.skyBdr }]}>
                <CameraView
                  style={StyleSheet.absoluteFill}
                  facing="back"
                  barcodeScannerSettings={{ barcodeTypes: ["qr"] }}
                  onBarcodeScanned={(ev) => void handleBarcodeScanned(ev)}
                />
                <View pointerEvents="none" style={styles.reticleWrap}>
                  <View style={[styles.reticle, { borderColor: pal.sky }]} />
                </View>
              </View>
            ) : null}

            <View style={styles.btnRow}>
              <PillButton
                pal={pal}
                primary
                style={styles.flex1}
                icon={<QrCode size={15} color={pal.pillActiveInk} strokeWidth={2.2} />}
                label={cameraOpen ? "Tắt Camera" : "Quét QR ghép đôi (4G/LAN)"}
                onPress={() => (cameraOpen ? setCameraOpen(false) : void openCamera())}
              />
              {cfg.mode ? (
                <PillButton
                  pal={pal}
                  label="Nối lại"
                  onPress={() => {
                    onReconnect();
                    onClose();
                  }}
                />
              ) : null}
            </View>

            {/* Section 3: Direct LAN IP Fallback */}
            <View style={styles.manualWrap}>
              <Text style={[styles.lbl, { color: pal.muted }]}>
                Hoặc nhập IP Wi-Fi của Laptop (vd: 192.168.1.5:48721):
              </Text>
              <View style={styles.btnRow}>
                <TextInput
                  value={manualInput}
                  onChangeText={setManualInput}
                  placeholder="192.168.1.5:48721"
                  placeholderTextColor={pal.muted}
                  autoCapitalize="none"
                  autoCorrect={false}
                  style={[
                    styles.input,
                    { backgroundColor: pal.inputBg, borderColor: pal.cardBorder, color: pal.ink },
                  ]}
                />
                <PillButton pal={pal} tone="sky" label="Nối IP" onPress={() => void submitManual()} />
              </View>
            </View>
          </ScrollView>

          <View style={[styles.footer, { borderTopColor: pal.cardBorder }]}>
            <PillButton
              pal={pal}
              small
              tone="rose"
              label="Xóa ghép đôi"
              onPress={() => {
                onForget();
                onClose();
              }}
            />
            <PillButton pal={pal} small label="Đóng" onPress={onClose} />
          </View>
        </View>
      </View>
    </Modal>
  );
}

const styles = StyleSheet.create({
  scrim: {
    flex: 1,
    justifyContent: "center",
    alignItems: "center",
    padding: 16,
  },
  dialog: {
    width: "100%",
    maxWidth: 400,
    maxHeight: "88%",
    borderRadius: 20,
    borderWidth: 1,
    padding: 16,
  },
  titleRow: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
    marginBottom: 4,
  },
  title: { fontSize: 16, fontWeight: "800" },
  desc: { fontSize: 12, textAlign: "center", marginBottom: 10 },
  scrollArea: { maxHeight: 460 },
  scrollContent: { paddingBottom: 4 },
  sectionBox: {
    borderRadius: 14,
    borderWidth: 1,
    padding: 12,
    marginBottom: 12,
  },
  sectionHead: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    marginBottom: 8,
  },
  sectionTitleWrap: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
  sectionTitle: { fontSize: 11, fontWeight: "800", letterSpacing: 0.4 },
  miniBtn: {
    flexDirection: "row",
    alignItems: "center",
    gap: 5,
    paddingHorizontal: 10,
    paddingVertical: 5,
    borderRadius: 999,
    borderWidth: 1,
  },
  miniBtnTxt: { fontSize: 11.5, fontWeight: "700" },
  laptopList: { gap: 8 },
  laptopRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
    padding: 10,
    borderRadius: 12,
    borderWidth: 1,
    overflow: "hidden",
  },
  laptopIcon: {
    width: 36,
    height: 36,
    borderRadius: 10,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  laptopMeta: { flex: 1 },
  laptopName: { fontSize: 13.5, fontWeight: "800" },
  laptopSub: { fontSize: 11, marginTop: 1 },
  connectBadge: {
    paddingHorizontal: 11,
    paddingVertical: 6,
    borderRadius: 999,
  },
  connectBadgeTxt: {
    color: "#050810",
    fontSize: 11.5,
    fontWeight: "800",
  },
  hintTxt: { fontSize: 12, lineHeight: 17 },
  camBox: {
    width: "100%",
    aspectRatio: 1,
    maxHeight: 220,
    borderRadius: 14,
    borderWidth: 1.5,
    overflow: "hidden",
    backgroundColor: "#000",
    marginBottom: 12,
  },
  reticleWrap: {
    position: "absolute",
    top: 0,
    right: 0,
    bottom: 0,
    left: 0,
    justifyContent: "center",
    alignItems: "center",
  },
  reticle: {
    width: "64%",
    height: "64%",
    borderRadius: 16,
    borderWidth: 2.5,
  },
  btnRow: { flexDirection: "row", gap: 8, alignItems: "center", marginBottom: 10 },
  flex1: { flex: 1 },
  manualWrap: { marginBottom: 4 },
  lbl: { fontSize: 11.5, fontWeight: "600", marginBottom: 6 },
  input: {
    flex: 1,
    minHeight: 42,
    borderRadius: 10,
    borderWidth: 1,
    paddingHorizontal: 11,
    fontSize: 12.5,
  },
  footer: {
    flexDirection: "row",
    justifyContent: "space-between",
    alignItems: "center",
    borderTopWidth: 1,
    paddingTop: 10,
    marginTop: 6,
  },
});
