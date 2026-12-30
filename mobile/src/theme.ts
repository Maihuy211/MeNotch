export type ThemeMode = "dark" | "light";

export interface MeNotchPalette {
  mode: ThemeMode;
  bg: string;
  bgElev: string;
  surface: string;
  card: string;
  cardBorder: string;
  ink: string;
  inkSoft: string;
  muted: string;
  pillBg: string;
  pillActiveBg: string;
  pillActiveInk: string;
  trackBg: string;
  inputBg: string;
  scrim: string;
  sky: string;
  skySoft: string;
  skyBdr: string;
  emerald: string;
  emeraldSoft: string;
  emeraldBdr: string;
  amber: string;
  amberSoft: string;
  amberBdr: string;
  violet: string;
  violetSoft: string;
  violetBdr: string;
  rose: string;
  roseSoft: string;
  roseBdr: string;
  ripple: string;
}

export const DARK_PALETTE: MeNotchPalette = {
  mode: "dark",
  bg: "#050810",
  bgElev: "#0b101d",
  surface: "#0d1322",
  card: "#101727",
  cardBorder: "rgba(255,255,255,0.10)",
  ink: "#f8fafc",
  inkSoft: "#cbd5e1",
  muted: "#94a3b8",
  pillBg: "rgba(255,255,255,0.068)",
  pillActiveBg: "#f8fafc",
  pillActiveInk: "#090d16",
  trackBg: "rgba(255,255,255,0.16)",
  inputBg: "rgba(255,255,255,0.06)",
  scrim: "rgba(3,5,11,0.84)",
  sky: "#38bdf8",
  skySoft: "rgba(56,189,248,0.16)",
  skyBdr: "rgba(56,189,248,0.52)",
  emerald: "#10b981",
  emeraldSoft: "rgba(16,185,129,0.16)",
  emeraldBdr: "rgba(16,185,129,0.52)",
  amber: "#f59e0b",
  amberSoft: "rgba(245,158,11,0.16)",
  amberBdr: "rgba(245,158,11,0.52)",
  violet: "#a78bfa",
  violetSoft: "rgba(167,139,250,0.16)",
  violetBdr: "rgba(167,139,250,0.55)",
  rose: "#f43f5e",
  roseSoft: "rgba(244,63,94,0.15)",
  roseBdr: "rgba(244,63,94,0.48)",
  ripple: "rgba(56,189,248,0.20)",
};

export const LIGHT_PALETTE: MeNotchPalette = {
  mode: "light",
  bg: "#f1f5fb",
  bgElev: "#ffffff",
  surface: "#ffffff",
  card: "#ffffff",
  cardBorder: "rgba(15,23,42,0.11)",
  ink: "#0f172a",
  inkSoft: "#334155",
  muted: "#475569",
  pillBg: "rgba(15,23,42,0.055)",
  pillActiveBg: "#0f172a",
  pillActiveInk: "#ffffff",
  trackBg: "rgba(15,23,42,0.14)",
  inputBg: "rgba(15,23,42,0.045)",
  scrim: "rgba(15,23,42,0.56)",
  sky: "#0284c7",
  skySoft: "rgba(2,132,199,0.12)",
  skyBdr: "rgba(2,132,199,0.44)",
  emerald: "#059669",
  emeraldSoft: "rgba(5,150,105,0.12)",
  emeraldBdr: "rgba(5,150,105,0.44)",
  amber: "#d97706",
  amberSoft: "rgba(217,119,6,0.12)",
  amberBdr: "rgba(217,119,6,0.44)",
  violet: "#7c3aed",
  violetSoft: "rgba(124,58,237,0.12)",
  violetBdr: "rgba(124,58,237,0.44)",
  rose: "#e11d48",
  roseSoft: "rgba(225,29,72,0.10)",
  roseBdr: "rgba(225,29,72,0.42)",
  ripple: "rgba(2,132,199,0.14)",
};
