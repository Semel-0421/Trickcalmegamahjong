/** Saved nickname, reused on later visits (plan 12 task 9). */
export const NICKNAME_KEY = "trickcal.nickname";

/** Same rule as the lobby field and the server: 1-12 characters, no control characters. */
export function validNickname(value: string): boolean {
  const size = Array.from(value.trim()).length;
  return size >= 1 && size <= 12 && !/\p{Cc}/u.test(value);
}

function storage(): Storage | undefined {
  try {
    return globalThis.localStorage;
  } catch {
    return undefined;
  }
}

export function loadNickname(store: Pick<Storage, "getItem"> | undefined = storage()): string | null {
  try {
    const value = store?.getItem(NICKNAME_KEY) ?? null;
    return value !== null && validNickname(value) ? value.trim() : null;
  } catch {
    return null;
  }
}

export function saveNickname(value: string, store: Pick<Storage, "setItem"> | undefined = storage()): void {
  if (!validNickname(value)) return;
  try {
    store?.setItem(NICKNAME_KEY, value.trim());
  } catch {
    // Private mode: the name just is not remembered.
  }
}
