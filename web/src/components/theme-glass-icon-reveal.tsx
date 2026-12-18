"use client";

import * as React from "react";

import { GlassIconReveal } from "@/components/ui/liquid-glass-logo-reveal";
import { useResolvedTheme } from "@/lib/theme";

export interface ThemeGlassIconRevealProps {
  className?: string;
  label?: string;
  tileSize?: number;
}

export function ThemeGlassIconReveal({
  className = "install-mark",
  label = "Lazel logo",
  tileSize = 132,
}: ThemeGlassIconRevealProps) {
  const theme = useResolvedTheme();
  const isDark = theme === "dark";

  return (
    <GlassIconReveal
      key={theme}
      logo={isDark ? "/dark.png" : "/light.png"}
      label={label}
      className={className}
      look={isDark ? "dark" : "light"}
      background={isDark ? "#09090b" : "#FFFFFF"}
      plateColor={isDark ? "#111114" : "#ffffff"}
      logoColor={isDark ? "#f2a900" : "#18120c"}
      tileSize={tileSize}
      loop={false}
    />
  );
}

export default ThemeGlassIconReveal;
