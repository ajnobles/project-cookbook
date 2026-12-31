import { type ReactNode, useState } from "react";
import GripIcon from "../icons/GripIcon";
import "../css/DragList.css";

interface Props<T> {
  items: T[];
  /** A unique, stable key for each item. */
  keyOf: (item: T) => string | number;
  /** Called when an item is dropped on another: move the item at `from` to `to`. */
  onMove: (from: number, to: number) => void;
  /** Turns dragging off, e.g. while saving. */
  isLocked?: boolean;
  /** Items one under another: the drop line runs across, above or below an item. */
  isVertical?: boolean;
  className?: string;
  /** An item's own CSS classes. */
  itemClass?: (item: T) => string;
  /** What each item shows, after its drag handle. */
  children: (item: T, index: number) => ReactNode;
}

/** A list whose items can be put in order by dragging them. A line shows where the dragged
 * item will go. */
export default function DragList<T>(props: Props<T>) {
  /** The item being dragged, and the one it's over, by index. */
  const [dragIndex, setDragIndex] = useState<number>();
  const [overIndex, setOverIndex] = useState<number>();

  const endDrag = () => {
    setDragIndex(undefined);
    setOverIndex(undefined);
  };

  /** Where the drop line shows on item i: on the side the dragged item will end up. */
  const dropSide = (i: number) => {
    if (dragIndex === undefined || overIndex !== i || i === dragIndex) return "";
    return i > dragIndex ? " drop-after" : " drop-before";
  };

  return (
    <ul
      className={`drag-list${props.isVertical ? " vertical" : ""} ${props.className ?? ""}`}
      // The whole list takes the drop, not only its items, so letting go in the gap between two
      // items still moves the dragged one to where the line shows
      onDragOver={(e) => {
        if (dragIndex === undefined) return; // not one of this list's items
        e.preventDefault(); // allows the drop
        e.dataTransfer.dropEffect = "move";
      }}
      onDragLeave={(e) => {
        // Out of the list, where a drop does nothing: no line. (Moving between its items also
        // comes here, with the item entered as relatedTarget.)
        const entered = e.relatedTarget;
        if (entered instanceof Node && !e.currentTarget.contains(entered)) setOverIndex(undefined);
      }}
      onDrop={(e) => {
        if (dragIndex === undefined) return;
        e.preventDefault();
        if (overIndex !== undefined && overIndex !== dragIndex) props.onMove(dragIndex, overIndex);
        endDrag();
      }}
    >
      {props.items.map((item, i) => (
        <li
          key={props.keyOf(item)}
          draggable={!props.isLocked}
          className={`drag-item ${props.itemClass?.(item) ?? ""}${i === dragIndex ? " dragging" : ""}${dropSide(i)}`}
          onDragStart={(e) => {
            setDragIndex(i);
            e.dataTransfer.effectAllowed = "move";
            e.dataTransfer.setData("text/plain", ""); // some browsers only drag with data
          }}
          onDragOver={() => dragIndex !== undefined && setOverIndex(i)}
          onDragEnd={endDrag}
        >
          <span className="drag-handle">
            <GripIcon />
          </span>
          {props.children(item, i)}
        </li>
      ))}
    </ul>
  );
}
