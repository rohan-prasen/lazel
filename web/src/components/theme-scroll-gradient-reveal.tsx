"use client";

import * as React from "react";

import {
  ScrollGradientReveal,
  type ScrollGradientRevealProps,
} from "@/components/ui/scroll-gradient-reveal";
import { useResolvedTheme } from "@/lib/theme";

const LIGHT_THEME_PROPS: Partial<ScrollGradientRevealProps> = {
  beforeColor: "#FFFFFF",
  afterColor: "#F3E9D8",
  gradient: ["#FAF6F0", "#EFE2CE", "#DEC49F", "#CEAA79", "#E3CEAE"],
  beforeTextColor: "#18120c",
  beforeTextColor2: "#9a4a00",
  afterTextColor: "#18120c",
  afterTextColor2: "#8a4200",
};

const DARK_THEME_PROPS: Partial<ScrollGradientRevealProps> = {
  beforeColor: "#09090b",
  afterColor: "#17120D",
  gradient: ["#1A140E", "#3D2D1E", "#7A5B3A", "#A88052", "#6A4D30", "#2F2318"],
  beforeTextColor: "#f5f5f7",
  beforeTextColor2: "#f2a900",
  afterTextColor: "#f8f3eb",
  afterTextColor2: "#f5be41",
};

export function ThemeScrollGradientReveal(props: ScrollGradientRevealProps) {
  const theme = useResolvedTheme();
  const palette = theme === "dark" ? DARK_THEME_PROPS : LIGHT_THEME_PROPS;
  return <ScrollGradientReveal {...props} {...palette} />;
}

export default ThemeScrollGradientReveal;
