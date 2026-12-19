export type ToastKind = "success" | "info" | "warning" | "error";

export interface LazelToastDetail {
  kind: ToastKind;
  title: string;
  description?: string;
  id?: string;
}

export type WorkbenchTab = "trace" | "install" | "cli";
export type TraceScenario = "cold" | "warm" | "parallel" | "affected" | "filter";
export type InstallPlatform = "macOS & Linux" | "Windows";

export interface OpenWorkbenchDetail {
  tab?: WorkbenchTab;
  scenario?: TraceScenario;
}

export interface OsChangeDetail {
  platform: InstallPlatform;
  source: "page" | "drawer";
}

export const EVENTS = {
  toast: "lazel:toast",
  openWorkbench: "lazel:open-workbench",
  openMobileNav: "lazel:open-mobile-nav",
  osChange: "lazel:os-change",
  scrollTo: "lazel:scroll-to",
  drawerState: "lazel:drawer-state",
} as const;

export function emitLazelToast(detail: LazelToastDetail) {
  window.dispatchEvent(new CustomEvent<LazelToastDetail>(EVENTS.toast, { detail }));
}

export function emitOpenWorkbench(detail: OpenWorkbenchDetail = {}) {
  window.dispatchEvent(new CustomEvent<OpenWorkbenchDetail>(EVENTS.openWorkbench, { detail }));
}

export function emitOpenMobileNav() {
  window.dispatchEvent(new CustomEvent(EVENTS.openMobileNav));
}

export function emitOsChange(detail: OsChangeDetail) {
  window.dispatchEvent(new CustomEvent<OsChangeDetail>(EVENTS.osChange, { detail }));
}

export function emitScrollTo(target: string) {
  window.dispatchEvent(
    new CustomEvent<{ target: string }>(EVENTS.scrollTo, { detail: { target } }),
  );
}

export function emitDrawerState(open: boolean) {
  window.dispatchEvent(
    new CustomEvent<{ open: boolean }>(EVENTS.drawerState, { detail: { open } }),
  );
}
