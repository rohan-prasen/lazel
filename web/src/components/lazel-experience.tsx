"use client";

import { ArrowCounterClockwise, Copy, X } from "@phosphor-icons/react";
import * as React from "react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";

import {
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerHeader,
  DrawerTitle,
} from "@/components/ui/drawer";
import { LenisScroll } from "@/components/ui/lenis-scroll";
import { Toaster } from "@/components/ui/sonner";
import { fetchReleasesClient } from "@/lib/releases";
import {
  EVENTS,
  type InstallPlatform,
  type LazelToastDetail,
  type OpenWorkbenchDetail,
  type OsChangeDetail,
  type TraceScenario,
  type WorkbenchTab,
  emitDrawerState,
  emitOsChange,
  emitScrollTo,
} from "@/lib/experience-events";
import {
  THEME_STORAGE_KEY,
  type ThemePreference,
  applyThemePreference,
  readThemePreference,
} from "@/lib/theme";

const PLATFORM_STORAGE_KEY = "lazel.install.platform";

const INSTALLERS: Record<
  InstallPlatform,
  { command: string; shell: string; path: string; note: string }
> = {
  "macOS & Linux": {
    command: "curl -LsSf https://lazel.rohanprasenkedari.dev/install.sh | bash",
    shell: "Bash / sh",
    path: "$HOME/.local/bin/lazel",
    note: "Verifies SHA-256 checksum before replacing binary",
  },
  Windows: {
    command:
      'powershell -ExecutionPolicy ByPass -c "irm https://lazel.rohanprasenkedari.dev/install.ps1 | iex"',
    shell: "PowerShell / cmd.exe",
    path: "%USERPROFILE%\\.local\\bin\\lazel.exe",
    note: "Native x86-64 & ARM64 ZIP with SHA-256 verification",
  },
};

interface TraceLine {
  prefix: string;
  body: string;
  tone: "default" | "cache" | "signal";
  delayMs: number;
}

interface ScenarioSpec {
  id: TraceScenario;
  label: string;
  command: string;
  summary: string;
  metric: string;
  lines: TraceLine[];
}

const SCENARIOS: ScenarioSpec[] = [
  {
    id: "parallel",
    label: "Parallel",
    command: "lazel run sink:build --concurrency 2",
    summary: "Four-task diamond, API and web run concurrently after core",
    metric: "206.0 ms cold, 2 slots",
    lines: [
      { prefix: "[core:build]", body: "compiled shared library", tone: "default", delayMs: 110 },
      { prefix: "[api:build]", body: "built API (slot 1)", tone: "default", delayMs: 260 },
      { prefix: "[web:build]", body: "built frontend (slot 2)", tone: "default", delayMs: 310 },
      { prefix: "[sink:build]", body: "packaged both outputs", tone: "signal", delayMs: 490 },
    ],
  },
  {
    id: "cold",
    label: "First run",
    command: "lazel run app:build",
    summary: "Rust generator runs before Python app, hashes inputs to .lazel/cache/",
    metric: "2 tasks, 0/2 cache hits",
    lines: [
      { prefix: "lazel:", body: "cache miss generator:build", tone: "default", delayMs: 90 },
      { prefix: "lazel:", body: "running generator:build", tone: "default", delayMs: 240 },
      { prefix: "lazel:", body: "cache miss app:build", tone: "default", delayMs: 400 },
      { prefix: "lazel:", body: "running app:build", tone: "signal", delayMs: 560 },
    ],
  },
  {
    id: "warm",
    label: "Cached run",
    command: "lazel run app:build",
    summary: "Verified SHA-256 inputs and upstream keys, outputs restored locally",
    metric: "2/2 cache hits, 7.4 ms typical",
    lines: [
      { prefix: "lazel:", body: "cache hit generator:build", tone: "cache", delayMs: 90 },
      { prefix: "lazel:", body: "cache hit app:build", tone: "cache", delayMs: 190 },
    ],
  },
  {
    id: "filter",
    label: "Filtered",
    command: 'lazel run build lint --filter "app-*"',
    summary: "Select bare tasks by project glob while running cross-project prerequisites",
    metric: "Preflight validated, exit 0",
    lines: [
      {
        prefix: "lazel:",
        body: "matched app-api:build, app-web:build, app-api:lint",
        tone: "default",
        delayMs: 100,
      },
      {
        prefix: "[core:build]",
        body: "cache hit (shared prerequisite)",
        tone: "cache",
        delayMs: 230,
      },
      {
        prefix: "[app-api:build]",
        body: "completed in services/api",
        tone: "default",
        delayMs: 390,
      },
      { prefix: "[app-web:build]", body: "completed in apps/web", tone: "default", delayMs: 440 },
      { prefix: "[app-api:lint]", body: "0 errors", tone: "signal", delayMs: 570 },
    ],
  },
];

const CLI_REFERENCE = [
  {
    cmd: "lazel run app:build",
    note: "Run target task and its declared prerequisites in order",
  },
  {
    cmd: "lazel run sink:build --concurrency 2",
    note: "Run ready tasks in parallel up to 2 worker slots after output preflight",
  },
  {
    cmd: 'lazel run build lint --filter "app-*"',
    note: "Match bare task names across projects using a glob pattern",
  },
  {
    cmd: "lazel run app:build --no-cache",
    note: "Bypass local cache reads and writes for a clean execution",
  },
  {
    cmd: "lazel update",
    note: "Fetch latest GitHub release, verify SHA-256 checksum, and swap atomically",
  },
  {
    cmd: "lazel --version",
    note: "Confirm installed binary version and PATH resolution",
  },
];

const NAV_DESTINATIONS = [
  { title: "Docs", href: "/docs", external: true },
  { title: "Config", href: "#config", external: false },
  { title: "Benchmarks", href: "#scheduler", external: false },
  { title: "Compare", href: "#compare", external: false },
  { title: "Roadmap", href: "#roadmap", external: false },
  { title: "Install", href: "#install", external: false },
];

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

function showToast(detail: LazelToastDetail) {
  const options = {
    id: detail.id,
    description: detail.description,
  };
  switch (detail.kind) {
    case "success":
      toast.success(detail.title, options);
      break;
    case "warning":
      toast.warning(detail.title, options);
      break;
    case "error":
      toast.error(detail.title, options);
      break;
    default:
      toast.info(detail.title, options);
      break;
  }
}

function readStoredPlatform(): InstallPlatform {
  try {
    const saved = localStorage.getItem(PLATFORM_STORAGE_KEY);
    if (saved === "Windows" || saved === "macOS & Linux") return saved;
  } catch {
    /* Optional in private browsing */
  }
  return "macOS & Linux";
}

function syncHeroInstallDom(next: InstallPlatform) {
  const cmdEl = document.querySelector<HTMLElement>("[data-hero-cmd-text]");
  if (cmdEl) cmdEl.textContent = INSTALLERS[next].command;
  for (const btn of document.querySelectorAll<HTMLButtonElement>("[data-hero-os]")) {
    const active = btn.dataset.heroOs === next;
    btn.classList.toggle("is-active", active);
    btn.setAttribute("aria-pressed", String(active));
  }
}

export function LazelExperience() {
  const [workbenchOpen, setWorkbenchOpen] = useState(false);
  const [mobileNavOpen, setMobileNavOpen] = useState(false);
  const [activeTab, setActiveTab] = useState<WorkbenchTab>("trace");
  const [scenarioId, setScenarioId] = useState<TraceScenario>("parallel");
  const [visibleLines, setVisibleLines] = useState<number>(4);
  const [isRunning, setIsRunning] = useState(false);
  const [platform, setPlatform] = useState<InstallPlatform>("macOS & Linux");
  const [activeSection, setActiveSection] = useState<string>("hero-thesis");
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const platformRef = useRef<InstallPlatform>("macOS & Linux");
  const timersRef = useRef<number[]>([]);
  const copiedTimerRef = useRef<number | null>(null);

  const scenario = useMemo(
    () => SCENARIOS.find((s) => s.id === scenarioId) ?? SCENARIOS[0],
    [scenarioId],
  );

  const clearTraceTimers = useCallback(() => {
    for (const id of timersRef.current) window.clearTimeout(id);
    timersRef.current = [];
  }, []);

  const runTrace = useCallback(
    (spec: ScenarioSpec, notifyOnFinish: boolean) => {
      clearTraceTimers();
      const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

      if (reduced) {
        setVisibleLines(spec.lines.length);
        setIsRunning(false);
        if (notifyOnFinish) {
          showToast({
            kind: spec.id === "warm" ? "success" : "info",
            id: "trace-complete",
            title: `Trace complete (${spec.label})`,
            description: spec.metric,
          });
        }
        return;
      }

      setVisibleLines(0);
      setIsRunning(true);

      spec.lines.forEach((line, idx) => {
        const timer = window.setTimeout(() => {
          setVisibleLines(idx + 1);
          if (idx === spec.lines.length - 1) {
            setIsRunning(false);
            if (notifyOnFinish) {
              showToast({
                kind: spec.id === "warm" ? "success" : "info",
                id: "trace-complete",
                title: "Trace finished (exit 0)",
                description: `${spec.command} (${spec.metric})`,
              });
            }
          }
        }, line.delayMs);
        timersRef.current.push(timer);
      });
    },
    [clearTraceTimers],
  );

  const handleCopy = useCallback(async (text: string, label: string, key: string) => {
    const ok = await copyText(text);
    if (ok) {
      setCopiedKey(key);
      if (copiedTimerRef.current) window.clearTimeout(copiedTimerRef.current);
      copiedTimerRef.current = window.setTimeout(() => setCopiedKey(null), 1600);
      showToast({
        kind: "success",
        id: `copy-${key}`,
        title: `Copied ${label}`,
        description: text,
      });
    } else {
      showToast({
        kind: "warning",
        id: `copy-${key}`,
        title: "Clipboard access blocked",
        description: "Select the command text and press Cmd/Ctrl+C.",
      });
    }
  }, []);

  const handlePlatformChange = useCallback((next: InstallPlatform, source: "page" | "drawer") => {
    platformRef.current = next;
    setPlatform(next);
    syncHeroInstallDom(next);
    try {
      localStorage.setItem(PLATFORM_STORAGE_KEY, next);
    } catch {
      /* Optional in private browsing */
    }
    emitOsChange({ platform: next, source });
  }, []);

  useEffect(() => {
    emitDrawerState(workbenchOpen || mobileNavOpen);
  }, [workbenchOpen, mobileNavOpen]);

  useEffect(() => {
    const stored = readStoredPlatform();
    platformRef.current = stored;
    setPlatform(stored);
    syncHeroInstallDom(stored);

    const isApple = /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent);
    for (const kbd of document.querySelectorAll<HTMLElement>("[data-mod-key]")) {
      kbd.textContent = isApple ? "⌘K" : "Ctrl K";
    }

    const onToastEvent = (event: Event) => {
      const detail = (event as CustomEvent<LazelToastDetail>).detail;
      if (detail) showToast(detail);
    };

    const onOpenWorkbench = (event: Event) => {
      const detail = (event as CustomEvent<OpenWorkbenchDetail>).detail ?? {};
      const nextTab = detail.tab ?? "trace";
      setActiveTab(nextTab);
      if (detail.scenario) {
        setScenarioId(detail.scenario);
        const spec = SCENARIOS.find((s) => s.id === detail.scenario) ?? SCENARIOS[0];
        runTrace(spec, false);
      }
      setMobileNavOpen(false);
      setWorkbenchOpen(true);
    };

    const onOpenMobileNav = () => {
      setActiveSection(document.documentElement.dataset.activeSection || "hero-thesis");
      setWorkbenchOpen(false);
      setMobileNavOpen(true);
    };

    const onOsChange = (event: Event) => {
      const detail = (event as CustomEvent<OsChangeDetail>).detail;
      if (!detail) return;
      platformRef.current = detail.platform;
      setPlatform(detail.platform);
      syncHeroInstallDom(detail.platform);
    };

    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        const target = event.target as HTMLElement | null;
        const inEditable =
          target &&
          (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable);
        if (inEditable) return;
        event.preventDefault();
        setMobileNavOpen(false);
        setWorkbenchOpen((prev) => !prev);
      }
    };

    window.addEventListener(EVENTS.toast, onToastEvent);
    window.addEventListener(EVENTS.openWorkbench, onOpenWorkbench);
    window.addEventListener(EVENTS.openMobileNav, onOpenMobileNav);
    window.addEventListener(EVENTS.osChange, onOsChange);
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener(EVENTS.toast, onToastEvent);
      window.removeEventListener(EVENTS.openWorkbench, onOpenWorkbench);
      window.removeEventListener(EVENTS.openMobileNav, onOpenMobileNav);
      window.removeEventListener(EVENTS.osChange, onOsChange);
      window.removeEventListener("keydown", onKeyDown);
      clearTraceTimers();
      if (copiedTimerRef.current) window.clearTimeout(copiedTimerRef.current);
    };
  }, [clearTraceTimers, runTrace]);

  useEffect(() => {
    const cleanups: Array<() => void> = [];

    // -1. Starlight-synced Auto / Light / Dark theme selector
    const themeSelect = document.querySelector<HTMLSelectElement>("[data-theme-select]");
    const syncThemeSelect = () => {
      const pref = readThemePreference();
      if (themeSelect) themeSelect.value = pref;
      applyThemePreference(pref, false);
    };
    syncThemeSelect();

    if (themeSelect) {
      const onThemeChange = () => {
        const next = themeSelect.value as ThemePreference;
        applyThemePreference(next, true);
      };
      themeSelect.addEventListener("change", onThemeChange);
      cleanups.push(() => themeSelect.removeEventListener("change", onThemeChange));
    }

    const schemeMq = window.matchMedia("(prefers-color-scheme: light)");
    const onSchemeChange = () => {
      if (readThemePreference() === "auto") {
        applyThemePreference("auto", true);
      }
    };
    schemeMq.addEventListener("change", onSchemeChange);
    cleanups.push(() => schemeMq.removeEventListener("change", onSchemeChange));

    const onStorage = (event: StorageEvent) => {
      if (event.key === THEME_STORAGE_KEY) syncThemeSelect();
    };
    window.addEventListener("storage", onStorage);
    cleanups.push(() => window.removeEventListener("storage", onStorage));

    // 0. Hero quick OS selector + copyable install pill
    for (const btn of document.querySelectorAll<HTMLButtonElement>("[data-hero-os]")) {
      const targetOs = btn.dataset.heroOs as InstallPlatform | undefined;
      if (!targetOs) continue;
      const onOsClick = () => handlePlatformChange(targetOs, "drawer");
      btn.addEventListener("click", onOsClick);
      cleanups.push(() => btn.removeEventListener("click", onOsClick));
    }

    const heroInstallCopy = document.querySelector<HTMLButtonElement>("[data-hero-copy-install]");
    if (heroInstallCopy) {
      const onHeroInstallCopy = () => {
        const activeOs = platformRef.current;
        void handleCopy(INSTALLERS[activeOs].command, `${activeOs} installer`, "hero-install");
      };
      heroInstallCopy.addEventListener("click", onHeroInstallCopy);
      cleanups.push(() => heroInstallCopy.removeEventListener("click", onHeroInstallCopy));
    }

    // 1. Mobile menu button -> Vaul bottom sheet
    const menuBtn = document.querySelector<HTMLButtonElement>(".menu-toggle");
    if (menuBtn) {
      const onMenuClick = (event: MouseEvent) => {
        event.preventDefault();
        setActiveSection(document.documentElement.dataset.activeSection || "hero-thesis");
        setWorkbenchOpen(false);
        setMobileNavOpen(true);
      };
      menuBtn.addEventListener("click", onMenuClick);
      cleanups.push(() => menuBtn.removeEventListener("click", onMenuClick));
    }

    // 2. [data-open-workbench] triggers
    for (const trigger of document.querySelectorAll<HTMLElement>("[data-open-workbench]")) {
      const onTriggerClick = () => {
        const tab = (trigger.dataset.workbenchTab as WorkbenchTab | undefined) ?? "trace";
        const preset = trigger.dataset.workbenchScenario as TraceScenario | undefined;

        let resolvedScenario: TraceScenario = preset ?? "parallel";
        if (!preset) {
          if (document.querySelector<HTMLInputElement>("#run-cold")?.checked) {
            resolvedScenario = "cold";
          } else if (document.querySelector<HTMLInputElement>("#run-warm")?.checked) {
            resolvedScenario = "warm";
          } else {
            resolvedScenario = "parallel";
          }
        }

        setActiveTab(tab);
        setScenarioId(resolvedScenario);
        const spec = SCENARIOS.find((s) => s.id === resolvedScenario) ?? SCENARIOS[0];
        runTrace(spec, false);
        setWorkbenchOpen(true);
      };
      trigger.addEventListener("click", onTriggerClick);
      cleanups.push(() => trigger.removeEventListener("click", onTriggerClick));
    }

    // 3. Replay Hero SVG pulses & trace lines on mode change
    const heroRadios = document.querySelectorAll<HTMLInputElement>(
      '.routing-plate input[name="hero-run"]',
    );
    const dagCompartment = document.querySelector<HTMLElement>(".dag-compartment");
    const traceWell = document.querySelector<HTMLElement>(".trace-well");
    const replayHeroAnimations = () => {
      if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
      if (dagCompartment) {
        for (const pulse of dagCompartment.querySelectorAll<SVGElement>(".pulse")) {
          pulse.style.animation = "none";
          pulse.getBoundingClientRect();
          pulse.style.animation = "";
        }
      }
      if (traceWell) {
        for (const line of traceWell.querySelectorAll<HTMLElement>(
          "samp span, .parallel-trace span",
        )) {
          line.style.animation = "none";
          line.getBoundingClientRect();
          line.style.animation = "";
        }
      }
    };
    for (const radio of heroRadios) {
      radio.addEventListener("change", replayHeroAnimations);
      cleanups.push(() => radio.removeEventListener("change", replayHeroAnimations));
    }

    // 4. Copy active command in Hero trace well
    const heroCopyBtn = document.querySelector<HTMLButtonElement>("[data-copy-hero-cmd]");
    if (heroCopyBtn) {
      const onHeroCopy = () => {
        const isParallel = document.querySelector<HTMLInputElement>("#run-par")?.checked;
        const cmd = isParallel ? "lazel run sink:build --concurrency 2" : "lazel run app:build";
        void handleCopy(cmd, "command", "hero-cmd");
      };
      heroCopyBtn.hidden = false;
      heroCopyBtn.addEventListener("click", onHeroCopy);
      cleanups.push(() => heroCopyBtn.removeEventListener("click", onHeroCopy));
    }

    // 5. Copy clean lazel.toml + bidirectional pin cross-highlighting
    const tomlCopyBtn = document.querySelector<HTMLButtonElement>("[data-copy-toml]");
    const tomlPre = document.querySelector<HTMLElement>(".annotated-toml code");
    if (tomlCopyBtn && tomlPre) {
      tomlCopyBtn.hidden = false;
      const onTomlCopy = () => {
        const cleanToml = (tomlPre.textContent || "").trim();
        void handleCopy(cleanToml, "lazel.toml", "toml");
      };
      tomlCopyBtn.addEventListener("click", onTomlCopy);
      cleanups.push(() => tomlCopyBtn.removeEventListener("click", onTomlCopy));
    }

    const configLayout = document.querySelector<HTMLElement>(".config-layout");
    if (configLayout) {
      let lockedPin: string | null = null;
      const applyPin = (pin: string | null) => {
        if (pin) {
          configLayout.dataset.activePin = pin;
        } else {
          delete configLayout.dataset.activePin;
        }
      };

      const ledgerItems = configLayout.querySelectorAll<HTMLElement>(".ledger-item[data-pin-item]");
      for (const item of ledgerItems) {
        const pin = item.dataset.pinItem!;
        const onEnter = () => {
          if (!lockedPin) applyPin(pin);
        };
        const onLeave = () => {
          if (!lockedPin) applyPin(null);
        };
        const onClick = () => {
          lockedPin = lockedPin === pin ? null : pin;
          applyPin(lockedPin);
        };
        item.addEventListener("mouseenter", onEnter);
        item.addEventListener("mouseleave", onLeave);
        item.addEventListener("click", onClick);
        cleanups.push(() => {
          item.removeEventListener("mouseenter", onEnter);
          item.removeEventListener("mouseleave", onLeave);
          item.removeEventListener("click", onClick);
        });
      }

      const tomlPins = configLayout.querySelectorAll<HTMLElement>(
        ".annotated-toml .pin-badge[data-pin]",
      );
      for (const badge of tomlPins) {
        const pin = badge.dataset.pin!;
        const onEnter = () => {
          if (!lockedPin) applyPin(pin);
        };
        const onLeave = () => {
          if (!lockedPin) applyPin(null);
        };
        const onClick = () => {
          lockedPin = lockedPin === pin ? null : pin;
          applyPin(lockedPin);
        };
        badge.addEventListener("mouseenter", onEnter);
        badge.addEventListener("mouseleave", onLeave);
        badge.addEventListener("click", onClick);
        cleanups.push(() => {
          badge.removeEventListener("mouseenter", onEnter);
          badge.removeEventListener("mouseleave", onLeave);
          badge.removeEventListener("click", onClick);
        });
      }
    }

    // 6. Cursor-tracking radiant blur on comparison cards
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (!reducedMotion) {
      const compareCards = document.querySelectorAll<HTMLElement>(
        ".compare-showcase, .compare-highlighted",
      );
      for (const card of compareCards) {
        const onPointerMove = (event: PointerEvent) => {
          const rect = card.getBoundingClientRect();
          card.style.setProperty("--glow-x", `${(event.clientX - rect.left).toFixed(1)}px`);
          card.style.setProperty("--glow-y", `${(event.clientY - rect.top).toFixed(1)}px`);
          card.dataset.cursorActive = "true";
        };
        const onPointerLeave = () => {
          delete card.dataset.cursorActive;
          card.style.removeProperty("--glow-x");
          card.style.removeProperty("--glow-y");
        };
        card.addEventListener("pointermove", onPointerMove, { passive: true });
        card.addEventListener("pointerleave", onPointerLeave);
        cleanups.push(() => {
          card.removeEventListener("pointermove", onPointerMove);
          card.removeEventListener("pointerleave", onPointerLeave);
        });
      }
    }

    // 6b. Live-sync shipped GitHub releases without requiring a static redeploy
    let releasesCancelled = false;
    void fetchReleasesClient().then((snapshot) => {
      if (releasesCancelled || !snapshot) return;

      for (const badge of document.querySelectorAll<HTMLElement>("[data-latest-release-badge]")) {
        badge.textContent = `${snapshot.latestTag} shipped`;
      }
      for (const range of document.querySelectorAll<HTMLElement>("[data-release-range]")) {
        range.textContent = snapshot.rangeLabel;
      }

      const list = document.querySelector<HTMLUListElement>("[data-shipped-releases-list]");
      if (list && snapshot.releases.length > 0) {
        const items = snapshot.releases.map((release) => {
          const li = document.createElement("li");
          const top = document.createElement("div");
          top.className = "milestone-top";

          const h3 = document.createElement("h3");
          h3.textContent = release.title;

          const tagSpan = document.createElement("span");
          tagSpan.className = "milestone-tag";

          const link = document.createElement("a");
          link.href = release.url;
          link.textContent = release.tag;

          tagSpan.appendChild(link);
          top.append(h3, tagSpan);

          const p = document.createElement("p");
          p.textContent = release.summary;

          li.append(top, p);
          return li;
        });
        list.replaceChildren(...items);
      }
    });
    cleanups.push(() => {
      releasesCancelled = true;
    });

    // 7. Clickable timing rows & bar ignition
    for (const row of document.querySelectorAll<HTMLElement>(".timing-row[data-copy-cmd]")) {
      const cmd = row.dataset.copyCmd!;
      const label = row.dataset.copyLabel || "benchmark command";
      const onRowClick = () => {
        void handleCopy(cmd, label, `bench-${label}`);
      };
      const onRowKey = (event: KeyboardEvent) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          void handleCopy(cmd, label, `bench-${label}`);
        }
      };
      row.addEventListener("click", onRowClick);
      row.addEventListener("keydown", onRowKey);
      cleanups.push(() => {
        row.removeEventListener("click", onRowClick);
        row.removeEventListener("keydown", onRowKey);
      });
    }

    const timingPlate = document.querySelector<HTMLElement>(".timing-plate");
    if (timingPlate) {
      if (reducedMotion || typeof IntersectionObserver === "undefined") {
        timingPlate.dataset.barsVisible = "true";
      } else {
        timingPlate.dataset.barsReady = "true";
        const barObserver = new IntersectionObserver(
          (entries) => {
            if (entries.some((e) => e.isIntersecting)) {
              timingPlate.dataset.barsVisible = "true";
              barObserver.disconnect();
            }
          },
          { threshold: 0.2 },
        );
        barObserver.observe(timingPlate);
        cleanups.push(() => barObserver.disconnect());
      }
    }

    return () => {
      for (const fn of cleanups) fn();
    };
  }, [handleCopy, handlePlatformChange, runTrace]);

  return (
    <>
      <LenisScroll trackSections />
      <Toaster />

      {/* Interactive Lazel Workbench Drawer (Vaul) */}
      <Drawer open={workbenchOpen} onOpenChange={setWorkbenchOpen}>
        <DrawerContent aria-label="Lazel interactive workbench">
          <div className="wb-inner">
            <DrawerHeader className="wb-header">
              <div className="wb-title-row">
                <div className="wb-title-block">
                  <DrawerTitle>Lazel Workbench</DrawerTitle>
                  <DrawerDescription>
                    Replay real task traces, copy verified installers, or grab CLI flags without
                    losing your scroll position.
                  </DrawerDescription>
                </div>
                <DrawerClose asChild>
                  <button type="button" className="wb-close" aria-label="Close workbench">
                    <X size={16} weight="regular" />
                  </button>
                </DrawerClose>
              </div>

              <div className="wb-tabs" role="tablist" aria-label="Workbench views">
                {(
                  [
                    ["trace", "Trace simulator"],
                    ["install", "Quick install"],
                    ["cli", "CLI reference"],
                  ] as const
                ).map(([id, label]) => (
                  <button
                    key={id}
                    type="button"
                    role="tab"
                    aria-selected={activeTab === id}
                    className={`wb-tab ${activeTab === id ? "is-active" : ""}`}
                    onClick={() => setActiveTab(id)}
                  >
                    {label}
                  </button>
                ))}
              </div>
            </DrawerHeader>

            <div className="wb-body" data-lenis-prevent="">
              {activeTab === "trace" && (
                <div className="wb-panel" role="tabpanel">
                  <div className="wb-scenario-bar" role="group" aria-label="Select run scenario">
                    {SCENARIOS.map((item) => (
                      <button
                        key={item.id}
                        type="button"
                        className={`wb-scenario-btn ${scenarioId === item.id ? "is-active" : ""}`}
                        onClick={() => {
                          setScenarioId(item.id);
                          runTrace(item, false);
                        }}
                      >
                        {item.label}
                      </button>
                    ))}
                  </div>

                  <div className="wb-terminal">
                    <div className="wb-terminal-bar">
                      <span className="wb-terminal-cmd">
                        <span className="prompt">$</span>
                        <code>{scenario.command}</code>
                      </span>
                      <div className="wb-terminal-actions">
                        <button
                          type="button"
                          className="wb-mini-btn"
                          onClick={() => runTrace(scenario, true)}
                        >
                          <ArrowCounterClockwise size={14} weight="regular" />
                          <span>{isRunning ? "Running" : "Replay"}</span>
                        </button>
                        <button
                          type="button"
                          className="wb-mini-btn"
                          onClick={() =>
                            handleCopy(scenario.command, "command", `wb-${scenario.id}`)
                          }
                        >
                          <Copy size={14} weight="regular" />
                          <span>{copiedKey === `wb-${scenario.id}` ? "Copied" : "Copy"}</span>
                        </button>
                      </div>
                    </div>

                    <div className="wb-terminal-output" aria-live="polite">
                      {scenario.lines.slice(0, visibleLines).map((line, i) => (
                        <div
                          key={`${scenario.id}-${i}`}
                          className={`wb-trace-line is-${line.tone}`}
                        >
                          <b>{line.prefix}</b> {line.body}
                        </div>
                      ))}
                      {isRunning && (
                        <div className="wb-trace-cursor" aria-hidden="true">
                          <span className="wb-cursor-block" />
                        </div>
                      )}
                    </div>

                    <div className="wb-terminal-foot">
                      <span>{scenario.summary}</span>
                      <span
                        className={`wb-status-pill ${isRunning ? "is-running" : scenario.id === "warm" ? "is-cached" : "is-ok"}`}
                      >
                        {isRunning ? "RUNNING" : scenario.metric}
                      </span>
                    </div>
                  </div>
                </div>
              )}

              {activeTab === "install" && (
                <div className="wb-panel" role="tabpanel">
                  <div className="wb-os-switch" role="group" aria-label="Target operating system">
                    {(["macOS & Linux", "Windows"] as const).map((os) => (
                      <button
                        key={os}
                        type="button"
                        className={`wb-os-btn ${platform === os ? "is-active" : ""}`}
                        onClick={() => handlePlatformChange(os, "drawer")}
                      >
                        {os}
                      </button>
                    ))}
                  </div>

                  <div className="wb-install-box">
                    <div className="wb-install-meta">
                      <span>{INSTALLERS[platform].shell}</span>
                      <code>{INSTALLERS[platform].path}</code>
                    </div>
                    <div className="wb-install-cmd-row">
                      <code>{INSTALLERS[platform].command}</code>
                      <button
                        type="button"
                        className="wb-copy-primary"
                        onClick={() =>
                          handleCopy(
                            INSTALLERS[platform].command,
                            `${platform} installer`,
                            `wb-install-${platform}`,
                          )
                        }
                      >
                        <Copy size={15} weight="regular" />
                        <span>{copiedKey === `wb-install-${platform}` ? "Copied" : "Copy"}</span>
                      </button>
                    </div>
                    <p className="wb-install-note">{INSTALLERS[platform].note}</p>
                  </div>

                  <div className="wb-post-grid">
                    <button
                      type="button"
                      className="wb-post-card"
                      onClick={() => handleCopy("lazel --version", "version check", "wb-ver")}
                    >
                      <span>Verify install</span>
                      <code>lazel --version</code>
                    </button>
                    <button
                      type="button"
                      className="wb-post-card"
                      onClick={() => handleCopy("lazel update", "self-update command", "wb-upd")}
                    >
                      <span>Self-update</span>
                      <code>lazel update</code>
                    </button>
                  </div>
                </div>
              )}

              {activeTab === "cli" && (
                <div className="wb-panel" role="tabpanel">
                  <div className="wb-cli-list">
                    {CLI_REFERENCE.map((item, idx) => {
                      const key = `cli-${idx}`;
                      return (
                        <button
                          key={item.cmd}
                          type="button"
                          className="wb-cli-row"
                          onClick={() => handleCopy(item.cmd, "CLI command", key)}
                        >
                          <div className="wb-cli-text">
                            <code>{item.cmd}</code>
                            <span>{item.note}</span>
                          </div>
                          <span className="wb-cli-action">
                            {copiedKey === key ? "Copied" : "Copy"}
                          </span>
                        </button>
                      );
                    })}
                  </div>
                </div>
              )}
            </div>
          </div>
        </DrawerContent>
      </Drawer>

      {/* Mobile Navigation Drawer (Vaul progressive enhancement) */}
      <Drawer open={mobileNavOpen} onOpenChange={setMobileNavOpen}>
        <DrawerContent aria-label="Mobile navigation drawer" className="mobile-drawer-content">
          <div className="mnav-inner">
            <DrawerHeader className="mnav-header">
              <div className="wb-title-row">
                <div>
                  <DrawerTitle>Navigate Lazel</DrawerTitle>
                  <DrawerDescription>
                    Jump smoothly to any section or documentation.
                  </DrawerDescription>
                </div>
                <DrawerClose asChild>
                  <button type="button" className="wb-close" aria-label="Close navigation">
                    <X size={16} weight="regular" />
                  </button>
                </DrawerClose>
              </div>
            </DrawerHeader>

            <div className="mnav-list" data-lenis-prevent="">
              {NAV_DESTINATIONS.map((item) => {
                const isActive = !item.external && `#${activeSection}` === item.href;
                if (item.external) {
                  return (
                    <a
                      key={item.href}
                      href={item.href}
                      className="mnav-item"
                      onClick={() => setMobileNavOpen(false)}
                    >
                      <span>{item.title}</span>
                    </a>
                  );
                }
                return (
                  <a
                    key={item.href}
                    href={item.href}
                    className={`mnav-item ${isActive ? "is-active" : ""}`}
                    onClick={(event) => {
                      event.preventDefault();
                      setMobileNavOpen(false);
                      window.setTimeout(() => emitScrollTo(item.href), 140);
                    }}
                  >
                    <span>{item.title}</span>
                  </a>
                );
              })}
            </div>

            <div className="mnav-actions">
              <button
                type="button"
                className="btn-primary mnav-btn"
                onClick={() => {
                  setMobileNavOpen(false);
                  window.setTimeout(() => {
                    setActiveTab("trace");
                    runTrace(SCENARIOS[0], false);
                    setWorkbenchOpen(true);
                  }, 180);
                }}
              >
                Open Workbench
              </button>
              <button
                type="button"
                className="btn-secondary mnav-btn"
                onClick={() => {
                  const cmd = INSTALLERS[platform].command;
                  setMobileNavOpen(false);
                  void handleCopy(cmd, `${platform} installer`, "mnav-install");
                }}
              >
                Copy Installer
              </button>
            </div>
          </div>
        </DrawerContent>
      </Drawer>
    </>
  );
}

export default LazelExperience;
