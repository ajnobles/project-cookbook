// Small helpers for lists.

/** A copy of `list` with the item at `from` moved to `to`; the items between shift over. */
export function moveItem<T>(list: T[], from: number, to: number): T[] {
  const moved = [...list];
  const [item] = moved.splice(from, 1);
  if (item !== undefined) moved.splice(to, 0, item);
  return moved;
}
