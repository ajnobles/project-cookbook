import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from "react";
import { Layout } from "../layout";
import "../css/Splitter.css";

interface Props {
  /** Side by side: dragging sets the list's width. Stacked: its height. */
  layout: Layout;
  /** Called with the list's new size in pixels, already kept within min and max. */
  onResize: (size: number) => void;
  /** Called with true when a drag starts and false when it ends. */
  onDraggingChange: (isDragging: boolean) => void;
  /** Double-click: back to the default size. */
  onReset: () => void;
  /** The list's smallest and largest size in pixels, for the current window. */
  limits: (container: DOMRect) => SizeLimits;
}

interface SizeLimits {
  min: number;
  max: number;
}

/** The list's size and its limits, rounded to pixels, for screen readers. */
interface SizeReport extends SizeLimits {
  now: number;
}

/** Keyboard step in pixels; Shift moves further. */
const STEP = 16;
const BIG_STEP = 64;

/** The divider between the project list and the project: drag it, or focus it and use the
 * arrow keys. It sits between the two in the grid, right after the list. */
export default function Splitter(props: Props) {
  const isSideBySide = ( props.layout === Layout.SideBySide );
  const shrinkKey = isSideBySide ? "ArrowLeft" : "ArrowUp";
  const growKey = isSideBySide ? "ArrowRight" : "ArrowDown";

  const divider = useRef<HTMLDivElement>(null);
  const [report, setReport] = useState<SizeReport>();
  /** Whether a drag is under way; a ref, so the cleanup below sees it as it is now. */
  const isDragging = useRef(false);
  /** The newest onDraggingChange, for the same reason. */
  const onDraggingChange = useRef(props.onDraggingChange);
  onDraggingChange.current = props.onDraggingChange;

  const setDragging = (value: boolean) => {
    isDragging.current = value;
    onDraggingChange.current(value);
  };

  // If the divider is removed during a drag (e.g. the list is collapsed with another finger),
  // the drag's end never reaches it, so end the drag here; otherwise App would never save again.
  useEffect(
    () => () => {
      if (isDragging.current) setDragging(false);
    },
    [],
  );

  /** The grid the divider sits in, and the list just before it. Missing only if the divider
   * isn't in its usual place, and then it does nothing. */
  const parts = () => {
    const container = divider.current?.parentElement;
    const list = divider.current?.previousElementSibling;
    return container && list ? { container, list } : undefined;
  };

  /** The list's size: its width side by side, its height stacked. */
  const sizeOf = (box: DOMRect) => (isSideBySide ? box.width : box.height);

  // Sizes are measured from the list's start, i.e. the grid's top-left corner
  const resizeTo = (container: HTMLElement, size: number) => {
    const { min, max } = props.limits(container.getBoundingClientRect());
    const sizeWithinLimits = Math.min(Math.max(size, min), max);
    props.onResize(Math.round(sizeWithinLimits));
  };

  // Keep the size and limits for screen readers up to date as the list or window changes.
  // The limits depend only on the layout, so a new limits function each draw changes nothing.
  useEffect(() => {
    const found = parts();
    if (!found) return;
    const measure = () => {
      const { min, max } = props.limits(found.container.getBoundingClientRect());
      const now = sizeOf(found.list.getBoundingClientRect());
      setReport({ now: Math.round(now), min: Math.round(min), max: Math.round(max) });
    };
    const observer = new ResizeObserver(measure);
    observer.observe(found.list);
    observer.observe(found.container);
    return () => observer.disconnect();
  }, [props.layout]);

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault(); // no text selection while dragging
    event.currentTarget.setPointerCapture(event.pointerId); // keep getting moves outside it
    setDragging(true);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const found = parts();
    if (!found) return;
    const box = found.container.getBoundingClientRect();
    const size = isSideBySide ? event.clientX - box.left : event.clientY - box.top;
    resizeTo(found.container, size);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.shiftKey ? BIG_STEP : STEP;
    let change: number;
    if (event.key === shrinkKey) change = -step;
    else if (event.key === growKey) change = step;
    else return; // not one of our keys
    event.preventDefault();
    const found = parts();
    if (!found) return;
    resizeTo(found.container, sizeOf(found.list.getBoundingClientRect()) + change);
  };

  return (
    <div
      ref={divider}
      className="splitter"
      role="separator"
      aria-orientation={isSideBySide ? "vertical" : "horizontal"}
      aria-label="Resize the project list (double-click to reset)"
      aria-valuenow={report?.now}
      aria-valuemin={report?.min}
      aria-valuemax={report?.max}
      title="Drag to resize; double-click to reset"
      tabIndex={0}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      // Ends a drag however it ends: button released, or the drag cancelled by the system
      onLostPointerCapture={() => setDragging(false)}
      onDoubleClick={props.onReset}
      onKeyDown={onKeyDown}
    />
  );
}
