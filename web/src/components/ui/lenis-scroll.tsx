"use client";

import Lenis from "lenis";
import { useEffect } from "react";

import { EVENTS } from "@/lib/experience-events";

interface SectionMeta {
  id: string;
  index: string;
  label: string;
}

const TRACKED_SECTIONS: SectionMeta[] = [
  { id: "hero-thesis", index: "01", label: "Task graph" },
  { id: "config", index: "02", label: "lazel.toml" },
  { id: "scheduler", index: "03", label: "Benchmarks" },
  { id: "compare", index: "04", label: "Compare" },
  { id: "roadmap", index: "05", label: "Roadmap" },
  { id: "install", index: "06", label: "Install" },
];

const SCROLL_OFFSET = -76;

function easeOutExpo(t: number): number {
  return t >= 1 ? 1 : 1 - Math.pow(2, -10 * t);
}

export interface LenisScrollProps {
  /** Enable active section tracking & masthead progress updates. */
  trackSections?: boolean;
}

export function LenisScroll({ trackSections = true }: LenisScrollProps) {
  useEffect(() => {
    const root = document.documentElement;
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

    let lenis: Lenis | null = null;
    let activeSectionId = "hero-thesis";

    const updateProgressAndHeader = (scrollY: number, limit: number) => {
      const progress = limit > 0 ? Math.min(1, Math.max(0, scrollY / limit)) : 0;
      root.style.setProperty("--scroll-progress", progress.toFixed(4));
      root.dataset.scrolled = scrollY > 18 ? "true" : "false";
    };

    const setActiveSection = (section: SectionMeta) => {
      if (activeSectionId === section.id && root.dataset.activeSection === section.id) return;
      activeSectionId = section.id;
      root.dataset.activeSection = section.id;

      const navLinks = document.querySelectorAll<HTMLAnchorElement>('.main-nav a[href^="#"]');
      for (const link of navLinks) {
        const isCurrent = link.getAttribute("href") === `#${section.id}`;
        if (isCurrent) {
          link.dataset.active = "true";
          link.setAttribute("aria-current", "true");
        } else {
          delete link.dataset.active;
          link.removeAttribute("aria-current");
        }
      }

      const readout = document.querySelector<HTMLElement>("[data-telemetry-readout]");
      if (readout) {
        readout.textContent = `${section.index}/06 · ${section.label}`;
      }
    };

    const computeActiveSection = () => {
      if (!trackSections) return;
      const probeY = window.innerHeight * 0.34;
      let chosen = TRACKED_SECTIONS[0];

      for (const meta of TRACKED_SECTIONS) {
        const el = document.getElementById(meta.id);
        if (!el) continue;
        const rect = el.getBoundingClientRect();
        if (rect.top <= probeY) {
          chosen = meta;
        }
      }

      // Snap to the last section when near the bottom of the document.
      const maxScroll = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
      if (maxScroll > 0 && window.scrollY >= maxScroll - 48) {
        const last = TRACKED_SECTIONS[TRACKED_SECTIONS.length - 1];
        if (document.getElementById(last.id)) chosen = last;
      }

      setActiveSection(chosen);
    };

    const startLenis = () => {
      if (reducedMotion.matches || lenis) return;
      lenis = new Lenis({
        lerp: 0.085,
        wheelMultiplier: 0.95,
        touchMultiplier: 1.15,
        smoothWheel: true,
        autoRaf: true,
      });

      lenis.on("scroll", (instance) => {
        updateProgressAndHeader(instance.scroll, instance.limit);
        computeActiveSection();
      });
    };

    const stopLenis = () => {
      if (!lenis) return;
      lenis.destroy();
      lenis = null;
    };

    const onNativeScroll = () => {
      if (lenis) return;
      const limit = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
      updateProgressAndHeader(window.scrollY, limit);
      computeActiveSection();
    };

    const scrollToTarget = (selector: string) => {
      const targetEl = document.querySelector<HTMLElement>(selector);
      if (!targetEl) return;

      if (lenis && !reducedMotion.matches) {
        lenis.scrollTo(targetEl, {
          offset: SCROLL_OFFSET,
          duration: 1.1,
          easing: easeOutExpo,
        });
      } else {
        const top = targetEl.getBoundingClientRect().top + window.scrollY + SCROLL_OFFSET;
        window.scrollTo({
          top: Math.max(0, top),
          behavior: reducedMotion.matches ? "auto" : "smooth",
        });
      }

      if (history.replaceState) {
        history.replaceState(null, "", selector);
      }
    };

    const onAnchorClick = (event: MouseEvent) => {
      if (
        event.defaultPrevented ||
        event.button !== 0 ||
        event.metaKey ||
        event.ctrlKey ||
        event.shiftKey ||
        event.altKey
      ) {
        return;
      }
      const anchor = (event.target as Element | null)?.closest<HTMLAnchorElement>('a[href^="#"]');
      if (!anchor) return;
      const href = anchor.getAttribute("href");
      if (!href || href === "#" || href === "#main-content") return;
      if (!document.querySelector(href)) return;

      event.preventDefault();
      scrollToTarget(href);
    };

    const onCustomScrollTo = (event: Event) => {
      const detail = (event as CustomEvent<{ target: string }>).detail;
      if (detail?.target) scrollToTarget(detail.target);
    };

    const onDrawerState = (event: Event) => {
      const open = (event as CustomEvent<{ open: boolean }>).detail?.open;
      if (!lenis) return;
      if (open) {
        lenis.stop();
      } else {
        lenis.start();
      }
    };

    const onMotionChange = () => {
      if (reducedMotion.matches) {
        stopLenis();
      } else {
        startLenis();
      }
    };

    startLenis();
    const initialLimit = Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
    updateProgressAndHeader(window.scrollY, initialLimit);
    computeActiveSection();

    window.addEventListener("scroll", onNativeScroll, { passive: true });
    window.addEventListener("resize", onNativeScroll, { passive: true });
    document.addEventListener("click", onAnchorClick);
    window.addEventListener(EVENTS.scrollTo, onCustomScrollTo);
    window.addEventListener(EVENTS.drawerState, onDrawerState);
    reducedMotion.addEventListener("change", onMotionChange);

    return () => {
      stopLenis();
      window.removeEventListener("scroll", onNativeScroll);
      window.removeEventListener("resize", onNativeScroll);
      document.removeEventListener("click", onAnchorClick);
      window.removeEventListener(EVENTS.scrollTo, onCustomScrollTo);
      window.removeEventListener(EVENTS.drawerState, onDrawerState);
      reducedMotion.removeEventListener("change", onMotionChange);
    };
  }, [trackSections]);

  return null;
}

export default LenisScroll;
