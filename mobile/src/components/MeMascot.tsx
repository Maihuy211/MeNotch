import React from "react";
import Svg, { Circle, Path } from "react-native-svg";

export function MeMascotIcon({ size = 24 }: { size?: number }) {
  return (
    <Svg width={size} height={size} viewBox="0 0 32 32" fill="none">
      <Path
        d="M6 12L9 5L14 9.2C14.6 9.07 15.3 9 16 9C16.7 9 17.4 9.07 18 9.2L23 5L26 12C27.2 13.6 28 15.7 28 18C28 23.5 22.8 27 16 27C9.2 27 4 23.5 4 18C4 15.7 4.8 13.6 6 12Z"
        fill="#131c31"
        stroke="#38bdf8"
        strokeWidth={1.8}
        strokeLinejoin="round"
      />
      <Circle cx={11.5} cy={17.5} r={2.6} fill="#38bdf8" />
      <Circle cx={20.5} cy={17.5} r={2.6} fill="#38bdf8" />
      <Circle cx={12.2} cy={16.8} r={0.9} fill="#ffffff" />
      <Circle cx={21.2} cy={16.8} r={0.9} fill="#ffffff" />
      <Path
        d="M14.4 21.6C15.1 22.4 16.9 22.4 17.6 21.6"
        stroke="#e2e8f0"
        strokeWidth={1.4}
        strokeLinecap="round"
      />
    </Svg>
  );
}
