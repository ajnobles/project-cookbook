/** Whether a mouse button (or a finger or pen) is down. */
let isPressed = false;
addEventListener("pointerdown", () => (isPressed = true), true);
addEventListener("pointerup", () => (isPressed = false), true);
addEventListener("pointercancel", () => (isPressed = false), true); // it became a drag

/** Waits for the click that's under way, if any. Clicking a button takes the focus from a field
 * when the mouse goes down, but the click only comes when it goes up. In between, the window
 * shouldn't change: that could move or block the button. */
export async function clickDone(): Promise<void> {
  do {
    await new Promise((resolve) => setTimeout(resolve, 20));
  } while (isPressed);
}
