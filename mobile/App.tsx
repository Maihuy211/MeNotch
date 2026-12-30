import React, { useState } from "react";
import {
  KeyboardAvoidingView,
  Platform,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  View,
} from "react-native";
import { StatusBar } from "expo-status-bar";
import * as Haptics from "expo-haptics";
import { SafeAreaProvider, useSafeAreaInsets } from "react-native-safe-area-context";
import {
  AppWindow,
  Moon,
  Music,
  Presentation,
  QrCode,
  SlidersHorizontal,
  Sparkles,
  Sun,
} from "lucide-react-native";
import { LiveScreenModal } from "./src/components/LiveScreenModal";
import { MeMascotIcon } from "./src/components/MeMascot";
import { PairingPinModal, PowerPinModal } from "./src/components/PinModals";
import { QrScannerModal } from "./src/components/QrScannerModal";
import { AiScreen } from "./src/screens/AiScreen";
import { AppsScreen } from "./src/screens/AppsScreen";
import { ControlScreen } from "./src/screens/ControlScreen";
import { MediaScreen } from "./src/screens/MediaScreen";
import { PresentScreen } from "./src/screens/PresentScreen";
import { DARK_PALETTE, LIGHT_PALETTE, ThemeMode } from "./src/theme";
import { TabId } from "./src/types";
import { useRemoteClient } from "./src/useRemoteClient";

const TABS: { id: TabId; label: string }[] = [
  { id: "control", label: "Điều khiển" },
  { id: "apps", label: "Ứng dụng" },
  { id: "present", label: "Trình chiếu" },
  { id: "media", label: "Nhạc & Máy" },
  { id: "ai", label: "AI & Skills" },
];

function MainApp() {
  const insets = useSafeAreaInsets();
  const [themeMode, setThemeMode] = useState<ThemeMode>("dark");
  const [activeTab, setActiveTab] = useState<TabId>("control");
  const [qrModal, setQrModal] = useState<{ open: boolean; autoCam: boolean }>({
    open: false,
    autoCam: false,
  });
  const [powerModal, setPowerModal] = useState<{
    open: boolean;
    action: string;
    extra: Record<string, unknown>;
  }>({ open: false, action: "", extra: {} });
  const [liveScreenOpen, setLiveScreenOpen] = useState(false);
  const [scrollEnabled, setScrollEnabled] = useState(true);

  const pal = themeMode === "dark" ? DARK_PALETTE : LIGHT_PALETTE;
  const client = useRemoteClient();

  const dotColor =
    client.status === "connected"
      ? pal.emerald
      : client.status === "error" || client.status === "offline"
        ? pal.rose
        : pal.amber;

  const selectTab = (id: TabId) => {
    void Haptics.selectionAsync();
    setActiveTab(id);
    if (id === "apps" && client.status === "connected") {
      client.refreshApps();
    }
  };

  const renderTabIcon = (id: TabId, color: string) => {
    switch (id) {
      case "control":
        return <SlidersHorizontal size={19} color={color} strokeWidth={1.9} />;
      case "apps":
        return <AppWindow size={19} color={color} strokeWidth={1.9} />;
      case "present":
        return <Presentation size={19} color={color} strokeWidth={1.9} />;
      case "media":
        return <Music size={19} color={color} strokeWidth={1.9} />;
      case "ai":
        return <Sparkles size={19} color={color} strokeWidth={1.9} />;
    }
  };

  return (
    <View style={[styles.root, { backgroundColor: pal.bg }]}>
      <StatusBar style={themeMode === "dark" ? "light" : "dark"} />

      {/* Top Glass Pill Header */}
      <View
        style={[
          styles.headerWrap,
          { paddingTop: Math.max(insets.top + 8, 14), backgroundColor: pal.bg },
        ]}
      >
        <View
          style={[
            styles.headerBar,
            { backgroundColor: pal.surface, borderColor: pal.cardBorder },
          ]}
        >
          <View style={styles.brand}>
            <View style={styles.mascotBox}>
              <MeMascotIcon size={24} />
            </View>
            <Text style={[styles.brandName, { color: pal.ink }]} numberOfLines={1}>
              MeNotch
            </Text>
          </View>

          <View style={styles.headerRight}>
            <Pressable
              onPress={() => setQrModal({ open: true, autoCam: false })}
              hitSlop={6}
              accessibilityRole="button"
              accessibilityLabel="Quản lý kết nối Laptop"
              android_ripple={{ color: pal.ripple }}
              style={[
                styles.statusPill,
                { backgroundColor: pal.pillBg, borderColor: pal.cardBorder },
              ]}
            >
              <View style={[styles.dot, { backgroundColor: dotColor }]} />
              <Text style={[styles.statusTxt, { color: pal.ink }]} numberOfLines={1}>
                {client.statusText}
              </Text>
            </Pressable>

            <Pressable
              onPress={() => setQrModal({ open: true, autoCam: true })}
              hitSlop={6}
              accessibilityRole="button"
              accessibilityLabel="Quét mã QR ghép đôi"
              android_ripple={{ color: pal.ripple }}
              style={[
                styles.iconBtn,
                { backgroundColor: pal.pillBg, borderColor: pal.cardBorder },
              ]}
            >
              <QrCode size={18} color={pal.inkSoft} strokeWidth={1.9} />
            </Pressable>

            <Pressable
              onPress={() => setThemeMode((m) => (m === "dark" ? "light" : "dark"))}
              hitSlop={6}
              accessibilityRole="button"
              accessibilityLabel="Đổi giao diện Tối hoặc Sáng"
              android_ripple={{ color: pal.ripple }}
              style={[
                styles.iconBtn,
                { backgroundColor: pal.pillBg, borderColor: pal.cardBorder },
              ]}
            >
              {themeMode === "dark" ? (
                <Moon size={18} color={pal.inkSoft} strokeWidth={1.9} />
              ) : (
                <Sun size={18} color={pal.amber} strokeWidth={1.9} />
              )}
            </Pressable>
          </View>
        </View>
      </View>

      {/* Main Content */}
      <KeyboardAvoidingView
        style={styles.flex1}
        behavior={Platform.OS === "ios" ? "padding" : undefined}
      >
        <ScrollView
          style={styles.flex1}
          scrollEnabled={scrollEnabled}
          contentContainerStyle={[
            styles.scrollBody,
            { paddingBottom: 102 + Math.max(insets.bottom, 10) },
          ]}
          keyboardShouldPersistTaps="handled"
          showsVerticalScrollIndicator={false}
        >
          {activeTab === "control" ? (
            <ControlScreen
              pal={pal}
              connectionStatus={client.status}
              discoveredLaptops={client.discoveredLaptops}
              wifiScanning={client.wifiScanning}
              wifiScanPct={client.wifiScanPct}
              wifiScanError={client.wifiScanError}
              onScanWifi={() => void client.scanWifiLaptops()}
              onSelectLaptop={(lap) => void client.connectToDiscoveredLan(lap.ip, lap.port, lap.host)}
              onOpenQrScanner={() => setQrModal({ open: true, autoCam: true })}
              snap={client.snap}
              wallpapers={client.wallpapers}
              sendTool={client.sendTool}
              uploadWallpaper={client.uploadWallpaper}
              onRequestPowerPin={(action, extra) => setPowerModal({ open: true, action, extra })}
              showToast={client.showToast}
            />
          ) : null}

          {activeTab === "apps" ? (
            <AppsScreen
              pal={pal}
              runningApps={client.runningApps}
              launchables={client.launchables}
              liveAgents={client.snap.live_agents}
              screenPeek={client.screenPeek}
              peekLoading={client.peekLoading}
              clipboardText={client.clipboardText}
              setClipboardText={client.setClipboardText}
              refreshApps={client.refreshApps}
              requestScreenPeek={client.requestScreenPeek}
              onOpenFullscreen={() => setLiveScreenOpen(true)}
              syncClipboard={client.syncClipboard}
              sendTool={client.sendTool}
            />
          ) : null}

          {activeTab === "present" ? (
            <PresentScreen
              pal={pal}
              isConnected={client.status === "connected"}
              isLanMode={client.isLanMode}
              screenPeek={client.screenPeek}
              requestScreenPeek={client.requestScreenPeek}
              onOpenFullscreen={() => setLiveScreenOpen(true)}
              sendInput={client.sendInput}
              sendTool={client.sendTool}
              showToast={client.showToast}
              onPadTouchActive={(active) => setScrollEnabled(!active)}
            />
          ) : null}

          {activeTab === "media" ? (
            <MediaScreen pal={pal} snap={client.snap} sendTool={client.sendTool} />
          ) : null}

          {activeTab === "ai" ? (
            <AiScreen
              pal={pal}
              skills={client.skills}
              chatLog={client.chatLog}
              quotaLabel={client.quotaLabel}
              sendAiPrompt={client.sendAiPrompt}
            />
          ) : null}
        </ScrollView>
      </KeyboardAvoidingView>

      {/* Floating 5-Tab Bottom Glass Dock */}
      <View
        style={[
          styles.dockWrap,
          { bottom: Math.max(insets.bottom + 8, 12) },
        ]}
      >
        <View
          style={[
            styles.dockBar,
            { backgroundColor: pal.surface, borderColor: pal.cardBorder },
          ]}
        >
          {TABS.map((t) => {
            const active = activeTab === t.id;
            return (
              <Pressable
                key={t.id}
                onPress={() => selectTab(t.id)}
                accessibilityRole="tab"
                accessibilityState={{ selected: active }}
                android_ripple={{ color: pal.ripple }}
                style={[
                  styles.tabBtn,
                  active && {
                    backgroundColor: pal.pillBg,
                    borderColor: pal.cardBorder,
                  },
                ]}
              >
                {renderTabIcon(t.id, active ? pal.sky : pal.muted)}
                <Text
                  style={[
                    styles.tabLbl,
                    { color: active ? pal.ink : pal.muted },
                  ]}
                  numberOfLines={1}
                >
                  {t.label}
                </Text>
              </Pressable>
            );
          })}
        </View>
      </View>

      {/* Floating Toast */}
      {client.toastMsg ? (
        <View
          pointerEvents="none"
          style={[
            styles.toast,
            {
              top: Math.max(insets.top + 64, 72),
              backgroundColor: pal.bgElev,
              borderColor: pal.skyBdr,
            },
          ]}
        >
          <Text style={[styles.toastTxt, { color: pal.ink }]}>{client.toastMsg}</Text>
        </View>
      ) : null}

      {/* Native Modals */}
      <QrScannerModal
        visible={qrModal.open}
        autoCamera={qrModal.autoCam}
        pal={pal}
        statusText={client.statusText}
        cfg={client.cfg}
        discoveredLaptops={client.discoveredLaptops}
        wifiScanning={client.wifiScanning}
        wifiScanPct={client.wifiScanPct}
        wifiScanError={client.wifiScanError}
        onScanWifi={() => void client.scanWifiLaptops()}
        onSelectLaptop={(lap) => client.connectToDiscoveredLan(lap.ip, lap.port, lap.host)}
        onClose={() => setQrModal({ open: false, autoCam: false })}
        onScanUrl={client.connectFromQrUrl}
        onReconnect={client.reconnectNow}
        onForget={() => void client.forgetPairing()}
      />

      <PairingPinModal
        visible={client.pairingModal.visible}
        pin={client.pairingModal.pin}
        pal={pal}
        onClose={client.closePairingModal}
      />

      <PowerPinModal
        visible={powerModal.open}
        actionLabel={powerModal.action}
        pal={pal}
        onCancel={() => setPowerModal({ open: false, action: "", extra: {} })}
        onConfirm={(pin) => {
          client.sendTool(
            "control_connectivity_power",
            { action: powerModal.action, ...powerModal.extra },
            pin
          );
          setPowerModal({ open: false, action: "", extra: {} });
        }}
      />

      <LiveScreenModal
        visible={liveScreenOpen}
        pal={pal}
        isConnected={client.status === "connected"}
        isLanMode={client.isLanMode}
        screenPeek={client.screenPeek}
        requestScreenPeek={client.requestScreenPeek}
        sendInput={client.sendInput}
        onClose={() => setLiveScreenOpen(false)}
      />
    </View>
  );
}

export default function App() {
  return (
    <SafeAreaProvider>
      <MainApp />
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1 },
  flex1: { flex: 1 },
  headerWrap: {
    paddingHorizontal: 14,
    paddingBottom: 10,
  },
  headerBar: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 8,
    paddingHorizontal: 10,
    paddingVertical: 8,
    borderRadius: 18,
    borderWidth: 1,
    elevation: 6,
  },
  brand: {
    flexDirection: "row",
    alignItems: "center",
    gap: 9,
    flexShrink: 1,
  },
  mascotBox: {
    width: 36,
    height: 36,
    borderRadius: 11,
    backgroundColor: "#090e1c",
    borderWidth: 1,
    borderColor: "rgba(56,189,248,0.46)",
    alignItems: "center",
    justifyContent: "center",
  },
  brandName: {
    fontSize: 15,
    fontWeight: "800",
    letterSpacing: -0.2,
  },
  headerRight: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
  statusPill: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
    minHeight: 36,
    paddingHorizontal: 10,
    borderRadius: 999,
    borderWidth: 1,
    overflow: "hidden",
  },
  dot: { width: 7, height: 7, borderRadius: 4 },
  statusTxt: { fontSize: 11.5, fontWeight: "700" },
  iconBtn: {
    width: 36,
    height: 36,
    borderRadius: 11,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
    overflow: "hidden",
  },
  scrollBody: {
    paddingHorizontal: 14,
    paddingTop: 2,
  },
  dockWrap: {
    position: "absolute",
    left: 12,
    right: 12,
  },
  dockBar: {
    flexDirection: "row",
    borderRadius: 20,
    borderWidth: 1,
    padding: 5,
    gap: 3,
    elevation: 12,
  },
  tabBtn: {
    flex: 1,
    minHeight: 52,
    borderRadius: 14,
    borderWidth: 1,
    borderColor: "transparent",
    alignItems: "center",
    justifyContent: "center",
    gap: 3,
    paddingHorizontal: 2,
    overflow: "hidden",
  },
  tabLbl: {
    fontSize: 10,
    fontWeight: "700",
  },
  toast: {
    position: "absolute",
    alignSelf: "center",
    maxWidth: "90%",
    paddingHorizontal: 16,
    paddingVertical: 9,
    borderRadius: 999,
    borderWidth: 1,
    elevation: 16,
  },
  toastTxt: { fontSize: 12.5, fontWeight: "700", textAlign: "center" },
});
