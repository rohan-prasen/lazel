"use client";

import Lenis from "lenis";
import { useEffect } from "react";

import { EVENTS } from "@/lib/experience-events";

const TRACKED_SECTION_IDS = ["hero-thesis", "config", "scheduler", "compare", "roadmap", "install"];

const SCROLL_OFFSET = -72;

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

    const setActiveSection = (sectionId: string) => {
      if (activeSectionId === sectionId && root.dataset.activeSection === sectionId) return;
      activeSectionId = sectionId;
      root.dataset.activeSection = sectionId;

      const navLinks = document.querySelectorAll<HTMLAnchorElement>('.main-nav a[href^="#"]');
      for (const link of navLinks) {
        const isCurrent = link.getAttribute("href") === `#${sectionId}`;
        if (isCurrent) {
          link.dataset.active = "true";
          link.setAttribute("aria-current", "true");
        } else {
          delete link.dataset.active;
          link.removeAttribute("aria-current");
        }
      }
    };

    // Track active section cleanly via IntersectionObserver (no window scroll listener).
    let sectionObserver: IntersectionObserver | null = null;
    if (trackSections && typeof IntersectionObserver !== "undefined") {
      const visibleMap = new Map<string, number>();
      sectionObserver = new IntersectionObserver(
        (entries) => {
          for (const entry of entries) {
            const id = entry.target.id;
            if (entry.isIntersecting) {
              visibleMap.set(id, entry.intersectionRatio);
            } else {
              visibleMap.delete(id);
            }
          }
          if (visibleMap.size === 0) return;
          for (const id of TRACKED_SECTION_IDS) {
            if (visibleMap.has(id)) {
              setActiveSection(id);
              break;
            }
          }
        },
        { rootMargin: "-25% 0px -55% 0px", threshold: [0, 0.2, 0.5] },
      );

      for (const id of TRACKED_SECTION_IDS) {
        const el = document.getElementById(id);
        if (el) sectionObserver.observe(el);
      }
    }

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
      });
    };

    const stopLenis = () => {
      if (!lenis) return;
      lenis.destroy();
      lenis = null;
    };

    const scrollToTarget = (selector: string) => {
      if (selector === "top") {
        if (lenis && !reducedMotion.matches) {
          lenis.scrollTo(0, { duration: 1.15, easing: easeOutExpo });
        } else {
          window.scrollTo({ top: 0, behavior: reducedMotion.matches ? "auto" : "smooth" });
        }
        return;
      }

      const targetEl = document.querySelector<HTMLElement>(selector);
      if (!targetEl) return;

      if (lenis && !reducedMotion.matches) {
        lenis.scrollTo(targetEl, {
          offset: SCROLL_OFFSET,
          duration: 1.05,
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
    setActiveSection("hero-thesis");

    document.addEventListener("click", onAnchorClick);
    window.addEventListener(EVENTS.scrollTo, onCustomScrollTo);
    window.addEventListener(EVENTS.drawerState, onDrawerState);
    reducedMotion.addEventListener("change", onMotionChange);

    return () => {
      stopLenis();
      sectionObserver?.disconnect();
      document.removeEventListener("click", onAnchorClick);
      window.removeEventListener(EVENTS.scrollTo, onCustomScrollTo);
      window.removeEventListener(EVENTS.drawerState, onDrawerState);
      reducedMotion.removeEventListener("change", onMotionChange);
    };
  }, [trackSections]);

  return null;
}

export default LenisScroll;
