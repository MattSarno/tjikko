export function pressedEscape(event: KeyboardEvent): boolean {
  const isSomethingOnTop = document.querySelector(":popover-open, :modal") !== null;

  return event.key === "Escape" && !isSomethingOnTop;
}
