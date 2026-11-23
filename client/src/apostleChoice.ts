import type { ApostleChoice } from "./protocol/ApostleChoice";

/** Apostle picked on the home screen, pre-applied to room creation and bot games (plan 12 task 10). */
export const APOSTLE_KEY = "trickcal.apostle";

function storage(): Storage | undefined {
  try {
    return globalThis.localStorage;
  } catch {
    return undefined;
  }
}

export function loadApostleChoice(store: Pick<Storage, "getItem"> | undefined = storage()): ApostleChoice | null {
  try {
    const raw = store?.getItem(APOSTLE_KEY);
    if (!raw) return null;
    const value = JSON.parse(raw) as Partial<ApostleChoice>;
    if (typeof value.apostle !== "string" || !value.apostle) return null;
    return { apostle: value.apostle, personality: value.personality ?? null };
  } catch {
    return null;
  }
}

export function saveApostleChoice(choice: ApostleChoice, store: Pick<Storage, "setItem"> | undefined = storage()): void {
  try {
    store?.setItem(APOSTLE_KEY, JSON.stringify(choice));
  } catch {
    // Private mode: the choice lasts until reload.
  }
}
