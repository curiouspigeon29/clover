import { PROFILE_COLORS, type ProfileColor } from "../types/profile";

export const COLOR_SWATCHES: Record<ProfileColor, string> = {
  sage: "#8A908C",
  moss: "#6E7570",
  fern: "#A8ADA9",
  mist: "#B7BCBB",
  slate: "#7C8188",
  sand: "#A39E94",
  bloom: "#9A9194",
  dusk: "#888C96",
};

export function isProfileColor(value: string): value is ProfileColor {
  return (PROFILE_COLORS as readonly string[]).includes(value);
}

export function swatch(color: string): string {
  if (isProfileColor(color)) {
    return COLOR_SWATCHES[color];
  }
  return COLOR_SWATCHES.sage;
}
