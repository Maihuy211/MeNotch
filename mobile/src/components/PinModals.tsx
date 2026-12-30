import React, { useState } from "react";
import { Modal, StyleSheet, Text, TextInput, View } from "react-native";
import { MeNotchPalette } from "../theme";
import { PillButton } from "./UiPrimitives";

export function PairingPinModal({
  visible,
  pin,
  pal,
  onClose,
}: {
  visible: boolean;
  pin: string;
  pal: MeNotchPalette;
  onClose: () => void;
}) {
  return (
    <Modal visible={visible} transparent animationType="fade" onRequestClose={onClose}>
      <View style={[styles.scrim, { backgroundColor: pal.scrim }]}>
        <View style={[styles.dialog, { backgroundColor: pal.bgElev, borderColor: pal.cardBorder }]}>
          <Text style={[styles.title, { color: pal.ink }]}>Ghép đôi thiết bị mới</Text>
          <Text style={[styles.desc, { color: pal.muted }]}>
            Bấm [Chấp nhận] trên MeNotch ở Laptop nếu khớp mã PIN (mã QR chỉ dùng 1 lần):
          </Text>
          <Text style={[styles.pinCode, { color: pal.sky }]}>{pin}</Text>
          <PillButton pal={pal} label="Đóng" onPress={onClose} />
        </View>
      </View>
    </Modal>
  );
}

export function PowerPinModal({
  visible,
  actionLabel,
  pal,
  onCancel,
  onConfirm,
}: {
  visible: boolean;
  actionLabel: string;
  pal: MeNotchPalette;
  onCancel: () => void;
  onConfirm: (pin: string) => void;
}) {
  const [pin, setPin] = useState("");

  const submit = () => {
    const clean = pin.trim();
    setPin("");
    onConfirm(clean);
  };

  return (
    <Modal visible={visible} transparent animationType="fade" onRequestClose={onCancel}>
      <View style={[styles.scrim, { backgroundColor: pal.scrim }]}>
        <View style={[styles.dialog, { backgroundColor: pal.bgElev, borderColor: pal.cardBorder }]}>
          <Text style={[styles.title, { color: pal.ink }]}>Xác nhận lệnh Nguồn</Text>
          <Text style={[styles.desc, { color: pal.muted }]}>
            Nhập mã PIN Nguồn (4–6 số) đã đặt trên Laptop để thực hiện: {actionLabel}
          </Text>
          <TextInput
            value={pin}
            onChangeText={setPin}
            keyboardType="number-pad"
            secureTextEntry
            maxLength={6}
            autoFocus
            placeholder="••••"
            placeholderTextColor={pal.muted}
            onSubmitEditing={submit}
            style={[
              styles.pinInput,
              { backgroundColor: pal.inputBg, borderColor: pal.skyBdr, color: pal.ink },
            ]}
          />
          <View style={styles.btnRow}>
            <PillButton
              pal={pal}
              style={styles.flex1}
              label="Hủy"
              onPress={() => {
                setPin("");
                onCancel();
              }}
            />
            <PillButton pal={pal} primary style={styles.flex1} label="Xác nhận" onPress={submit} />
          </View>
        </View>
      </View>
    </Modal>
  );
}

const styles = StyleSheet.create({
  scrim: { flex: 1, justifyContent: "center", alignItems: "center", padding: 20 },
  dialog: {
    width: "100%",
    maxWidth: 360,
    borderRadius: 20,
    borderWidth: 1,
    padding: 20,
    alignItems: "center",
  },
  title: { fontSize: 16.5, fontWeight: "800", marginBottom: 8 },
  desc: { fontSize: 13, textAlign: "center", lineHeight: 19, marginBottom: 14 },
  pinCode: { fontSize: 34, fontWeight: "800", letterSpacing: 6, marginBottom: 16 },
  pinInput: {
    width: "100%",
    minHeight: 50,
    borderRadius: 12,
    borderWidth: 1.5,
    fontSize: 22,
    fontWeight: "800",
    letterSpacing: 6,
    textAlign: "center",
    marginBottom: 16,
  },
  btnRow: { flexDirection: "row", gap: 10, width: "100%" },
  flex1: { flex: 1 },
});
