import type { Seat } from "../protocol/Seat";

export function artFor(seat: Seat, apostle?: string): { still: string; icon: string } {
  let index = seat;
  if (apostle) {
    index = 0;
    for (const letter of apostle) index = (31 * index + letter.codePointAt(0)!) % 8;
  }
  const base = `${import.meta.env.BASE_URL}art/placeholder/`;
  return { still: `${base}cutin_${index}.png`, icon: `${base}icon_${index}.png` };
}
