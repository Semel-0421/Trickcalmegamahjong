/** Phones and tablets play the table landscape only. Every other screen (lobby, picker, room) works in portrait. */
export function shouldShowRotateGate(screen: string, portrait: boolean, coarsePointer: boolean): boolean {
  return screen === "table" && portrait && coarsePointer;
}

/**
 * Keeps `body[data-rotate-gate]` in step with the current screen and orientation.
 * The CSS shows the gate (and hides the app) only while the attribute is "on".
 * Returns a function to call with the screen each time the app redraws.
 */
export function watchRotateGate(
  body: HTMLElement = document.body,
  query: (media: string) => MediaQueryList | null = media => (typeof matchMedia === "function" ? matchMedia(media) : null),
): (screen: string) => void {
  const portrait = query("(orientation: portrait)");
  const coarse = query("(pointer: coarse)");
  let current = "lobby";
  const apply = () => {
    body.dataset.rotateGate = shouldShowRotateGate(current, portrait?.matches === true, coarse?.matches === true) ? "on" : "off";
  };
  portrait?.addEventListener("change", apply);
  coarse?.addEventListener("change", apply);
  apply();
  return screen => {
    current = screen;
    apply();
  };
}
