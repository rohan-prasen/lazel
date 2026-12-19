"use client";

import type Lenis from "lenis";
import { useEffect } from "react";

import { EVENTS } from "@/lib/experience-events";

const TRACKED_SECTION_IDS = ["hero-thesis", "config", "scheduler", "compare", "roadmap", "install"];

const SCROLL_OFFSET = -72;

export interface LenisScrollProps {
  /** Enable active section tracking & masthead progress updates. */
  trackSections?: boolean;
}

export function LenisScroll({ trackSections = true }: LenisScrollProps) {
  useEffect(() => {
    const root = document.documentElement;
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const finePointer = window.matchMedia("(pointer: fine)");

    let disposed = false;
    let lenis: Lenis | null = null;
    let drawerOpen = false;
    let activeSectionId = "hero-thesis";
    let idleHandle: number | null = null;
    let progressRaf: number | null = null;

    const persistScrollY = () => {
      try {
        sessionStorage.setItem("lazel.scroll.y", String(Math.round(window.scrollY)));
      } catch {
        /* Storage optional in private browsing */
      }
    };

    const updateProgressAndHeader = () => {
      progressRaf = null;
      const scrollY = window.scrollY;
      const limit = root.scrollHeight - window.innerHeight;
      const progress = limit > 0 ? Math.min(1, Math.max(0, scrollY / limit)) : 0;
      root.style.setProperty("--scroll-progress", progress.toFixed(4));
      root.dataset.scrolled = scrollY > 18 ? "true" : "false";
      persistScrollY();
    };

    const scheduleProgressSync = () => {
      if (progressRaf !== null) return;
      progressRaf = window.requestAnimationFrame(updateProgressAndHeader);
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

    const cancelPendingInit = () => {
      if (idleHandle === null) return;
      if (typeof window.cancelIdleCallback === "function") {
        window.cancelIdleCallback(idleHandle);
      } else {
        window.clearTimeout(idleHandle);
      }
      idleHandle = null;
    };

    const stopLenis = () => {
      cancelPendingInit();
      if (!lenis) return;
      lenis.destroy();
      lenis = null;
    };

    const mountLenis = async () => {
      if (disposed || lenis || reducedMotion.matches || !finePointer.matches) return;
      try {
        const { default: LenisCtor } = await import("lenis");
        if (disposed || lenis || reducedMotion.matches || !finePointer.matches) return;

        // Matches gyotaku.app's steady Lenis damping (lerp: 0.12, stopInertiaOnNavigate).
        const instance = new LenisCtor({
          lerp: 0.12,
          wheelMultiplier: 1,
          smoothWheel: true,
          syncTouch: false,
          autoRaf: true,
          stopInertiaOnNavigate: true,
        });

        lenis = instance;
        if (drawerOpen) instance.stop();
      } catch {
        // Native browser scroll remains active when optional smoothing cannot load.
      }
    };

    const scheduleLenisInit = () => {
      if (disposed || lenis || reducedMotion.matches || !finePointer.matches) return;
      cancelPendingInit();
      if (typeof window.requestIdleCallback === "function") {
        idleHandle = window.requestIdleCallback(
          () => {
            idleHandle = null;
            void mountLenis();
          },
          { timeout: 1200 },
        );
      } else {
        idleHandle = window.setTimeout(() => {
          idleHandle = null;
          void mountLenis();
        }, 250);
      }
    };

    const scrollToTarget = (selector: string) => {
      if (selector === "top") {
        if (lenis && !reducedMotion.matches) {
          lenis.scrollTo(0, { lock: false });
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
          lock: false,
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
      drawerOpen = Boolean((event as CustomEvent<{ open: boolean }>).detail?.open);
      if (!lenis) return;
      if (drawerOpen) {
        lenis.stop();
      } else {
        lenis.start();
      }
    };

    const onEnvironmentChange = () => {
      if (reducedMotion.matches || !finePointer.matches) {
        stopLenis();
      } else {
        scheduleLenisInit();
      }
    };

    updateProgressAndHeader();
    scheduleLenisInit();

    window.addEventListener("scroll", scheduleProgressSync, { passive: true });
    window.addEventListener("resize", scheduleProgressSync, { passive: true });
    window.addEventListener("pagehide", persistScrollY);
    window.addEventListener("beforeunload", persistScrollY);
    setActiveSection("hero-thesis");

    document.addEventListener("click", onAnchorClick);
    window.addEventListener(EVENTS.scrollTo, onCustomScrollTo);
    window.addEventListener(EVENTS.drawerState, onDrawerState);
    reducedMotion.addEventListener("change", onEnvironmentChange);
    finePointer.addEventListener("change", onEnvironmentChange);

    return () => {
      disposed = true;
      stopLenis();
      if (progressRaf !== null) window.cancelAnimationFrame(progressRaf);
      window.removeEventListener("scroll", scheduleProgressSync);
      window.removeEventListener("resize", scheduleProgressSync);
      window.removeEventListener("pagehide", persistScrollY);
      window.removeEventListener("beforeunload", persistScrollY);
      sectionObserver?.disconnect();
      document.removeEventListener("click", onAnchorClick);
      window.removeEventListener(EVENTS.scrollTo, onCustomScrollTo);
      window.removeEventListener(EVENTS.drawerState, onDrawerState);
      reducedMotion.removeEventListener("change", onEnvironmentChange);
      finePointer.removeEventListener("change", onEnvironmentChange);
    };
  }, [trackSections]);

  return null;
}

export default LenisScroll;
