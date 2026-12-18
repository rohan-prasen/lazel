"use client";

import { useEffect, useState } from "react";

export type ThemePreference = "auto" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";

export const THEME_STORAGE_KEY = "starlight-theme";

export function readThemePreference(): ThemePreference {
  try {
    const raw = localStorage.getItem(THEME_STORAGE_KEY);
    if (raw === "light" || raw === "dark") return raw;
  } catch {
    /* Storage optional in private browsing */
  }
  return "auto";
}

export function resolveTheme(pref: ThemePreference): ResolvedTheme {
  if (pref === "light" || pref === "dark") return pref;
  if (typeof window !== "undefined" && window.matchMedia) {
    return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  return "dark";
}

export function applyThemePreference(pref: ThemePreference, animate = true): ResolvedTheme {
  const resolved = resolveTheme(pref);
  const root = document.documentElement;

  try {
    localStorage.setItem(THEME_STORAGE_KEY, pref === "auto" ? "" : pref);
  } catch {
    /* Storage optional */
  }

  const commit = () => {
    root.dataset.theme = resolved;
    root.dataset.themePref = pref;
  };

  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const docWithVT = document as Document & {
    startViewTransition?: (cb: () => void) => { finished: Promise<void> };
  };

  if (animate && !reduced && typeof docWithVT.startViewTransition === "function") {
    docWithVT.startViewTransition(commit);
  } else if (animate && !reduced) {
    root.classList.add("theme-transitioning");
    commit();
    window.setTimeout(() => root.classList.remove("theme-transitioning"), 280);
  } else {
    commit();
  }

  return resolved;
}

export function useResolvedTheme(): ResolvedTheme {
  // Always start with "light" so SSR and initial hydration match with zero mismatch,
  // then sync immediately in useEffect to document.documentElement.dataset.theme.
  const [theme, setTheme] = useState<ResolvedTheme>("light");

  useEffect(() => {
    const root = document.documentElement;
    const sync = () => {
      const next = root.dataset.theme === "dark" ? "dark" : "light";
      setTheme(next);
    };
    sync();

    const observer = new MutationObserver(sync);
    observer.observe(root, { attributes: true, attributeFilter: ["data-theme"] });
    return () => observer.disconnect();
  }, []);

  return theme;
}
