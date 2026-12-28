export function pressedEscape(event: KeyboardEvent): boolean {
  const isMenuOpen = document.querySelector(":popover-open") !== null;

  return event.key === "Escape" && !isMenuOpen;
}
