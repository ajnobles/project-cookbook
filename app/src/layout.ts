// How the project list and the project are arranged, and how big the list is in each
// arrangement. No drawing here: App, the header, the list and the divider use it.
// In order: types, constants, then functions (the layout, the list's size, saving the sizes,
// the automatic layout switch).

/** How the list and the pane are arranged. Each value is also its name as text (used in the
 * CSS class and as the key for the saved list sizes). */
export enum Layout {
  SideBySide = "side",
  Stacked = "stacked",
}

/** The list's size in pixels for each layout, set with the divider. A layout left out has its
 * default size. */
export type ListSizes = Partial<Record<Layout, number>>;

/** How big the list may be in one layout: its width side by side, its height stacked. */
interface ListSizeRule {
  /** The size before the divider is moved, as CSS. */
  defaultSize: string;
  /** The smallest size, in rem. */
  minRem: number;
  /** The largest size, as a share of the space for the list and the project (0.5 = half). */
  maxShare: number;
}

/** Narrower than this, the list and the project are stacked. */
export const NARROW = "(max-width: 700px)";

/** The one place the list's sizes are set; the divider's limits and the CSS both come from it. */
const LIST_SIZE: Record<Layout, ListSizeRule> = {
  [Layout.SideBySide]: { defaultSize: "16rem", minRem: 10, maxShare: 0.5 },
  [Layout.Stacked]: { defaultSize: "40%", minRem: 6, maxShare: 0.7 },
};

/** Where the window keeps the list sizes between runs (its localStorage). */
const LIST_SIZES_KEY = "listSizes";

/** Where the window keeps the automatic layout switch setting (a window-only setting, so not
 * in the app's settings file). */
const AUTO_LAYOUT_KEY = "autoLayout";

/** The layout that fits the window's width now. */
export function layoutForWidth(): Layout {
  return window.matchMedia(NARROW).matches ? Layout.Stacked : Layout.SideBySide;
}

/** The list's smallest and largest size in pixels, for the divider. */
export function listLimits(layout: Layout, container: DOMRect) {
  const rule = LIST_SIZE[layout];
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
  const space = layout === Layout.SideBySide ? container.width : container.height;
  return { min: rule.minRem * rem, max: space * rule.maxShare };
}

/** The list's size as CSS: the size set with the divider, kept within the same limits (so they
 * hold while the window is resized), or the default. */
export function listSizeCss(layout: Layout, size?: number): string {
  const rule = LIST_SIZE[layout];
  if (size === undefined) return rule.defaultSize;
  return `clamp(${rule.minRem}rem, ${size}px, ${rule.maxShare * 100}%)`;
}

/** The list sizes saved in an earlier run. Anything that isn't a number is left out. */
export function savedListSizes(): ListSizes {
  try {
    const saved = JSON.parse(localStorage.getItem(LIST_SIZES_KEY) ?? "{}");
    const sizes: ListSizes = {};
    for (const layout of Object.values(Layout)) {
      if (typeof saved[layout] === "number") sizes[layout] = saved[layout];
    }
    return sizes;
  } catch {
    return {}; // not JSON: start from the defaults
  }
}

/** Saves the list sizes for the next run. */
export function saveListSizes(sizes: ListSizes) {
  localStorage.setItem(LIST_SIZES_KEY, JSON.stringify(sizes));
}

/** Whether resizing the window past NARROW sets the layout. On unless turned off in Settings
 * (saved as JSON false; anything else, or nothing saved, is on). */
export function savedAutoLayout(): boolean {
  try {
    return JSON.parse(localStorage.getItem(AUTO_LAYOUT_KEY) ?? "true") !== false;
  } catch {
    return true; // not JSON: on
  }
}

/** Saves the automatic layout switch setting for the next run. */
export function saveAutoLayout(isOn: boolean) {
  localStorage.setItem(AUTO_LAYOUT_KEY, JSON.stringify(isOn));
}
