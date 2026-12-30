import React, { useState } from "react";
import { StyleSheet, Text, TextInput, View } from "react-native";
import { Sparkles, Zap } from "lucide-react-native";
import { GlassCard, LiveChip, PillButton, SectionHeader } from "../components/UiPrimitives";
import { MeNotchPalette } from "../theme";
import { ChatMessage, SkillItem } from "../types";

interface Props {
  pal: MeNotchPalette;
  skills: SkillItem[];
  chatLog: ChatMessage[];
  quotaLabel: string;
  sendAiPrompt: (prompt: string) => void;
}

export function AiScreen({ pal, skills, chatLog, quotaLabel, sendAiPrompt }: Props) {
  const [input, setInput] = useState("");

  const submit = () => {
    const clean = input.trim();
    if (!clean) return;
    setInput("");
    sendAiPrompt(clean);
  };

  return (
    <View>
      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Zap size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Skills 1 chạm (Markdown Harness)"
        />
        <View style={styles.skillsWrap}>
          {skills.map((s) => (
            <PillButton
              key={s.trigger}
              pal={pal}
              small
              tone="sky"
              label={s.trigger}
              onPress={() => sendAiPrompt(s.trigger)}
            />
          ))}
        </View>
      </GlassCard>

      <GlassCard pal={pal}>
        <SectionHeader
          pal={pal}
          icon={<Sparkles size={16} color={pal.muted} strokeWidth={1.85} />}
          title="Chat AI điều khiển Laptop"
          right={<LiveChip pal={pal} label={quotaLabel} tone="emerald" />}
        />

        <View style={styles.chatBox}>
          {chatLog.map((m) => (
            <View
              key={m.id}
              style={[
                styles.msgBubble,
                m.role === "user"
                  ? { alignSelf: "flex-end", backgroundColor: pal.pillActiveBg }
                  : {
                      alignSelf: "flex-start",
                      backgroundColor: pal.pillBg,
                      borderColor: pal.cardBorder,
                      borderWidth: 1,
                    },
              ]}
            >
              <Text
                style={[
                  styles.msgTxt,
                  { color: m.role === "user" ? pal.pillActiveInk : pal.ink },
                ]}
              >
                {m.text}
              </Text>
            </View>
          ))}
        </View>

        <View style={styles.row}>
          <TextInput
            value={input}
            onChangeText={setInput}
            onSubmitEditing={submit}
            returnKeyType="send"
            placeholder="Ra lệnh cho MeNotch AI..."
            placeholderTextColor={pal.muted}
            style={[
              styles.input,
              { backgroundColor: pal.inputBg, borderColor: pal.cardBorder, color: pal.ink },
            ]}
          />
          <PillButton pal={pal} primary label="Gửi" onPress={submit} />
        </View>
      </GlassCard>
    </View>
  );
}

const styles = StyleSheet.create({
  skillsWrap: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
  chatBox: { gap: 8, marginBottom: 12 },
  msgBubble: {
    maxWidth: "88%",
    borderRadius: 14,
    paddingHorizontal: 13,
    paddingVertical: 10,
  },
  msgTxt: { fontSize: 13.5, lineHeight: 20 },
  row: { flexDirection: "row", gap: 8 },
  input: {
    flex: 1,
    minHeight: 44,
    borderRadius: 11,
    borderWidth: 1,
    paddingHorizontal: 12,
    fontSize: 14,
  },
});
