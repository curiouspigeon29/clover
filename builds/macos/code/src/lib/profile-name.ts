export const NAME_MAX_CHARS = 40;

export function normalizeProfileName(name: string): string {
  return name.trim();
}

export function validateProfileName(name: string): string | null {
  const trimmed = normalizeProfileName(name);
  if (trimmed.length === 0) {
    return "Name is required.";
  }
  if ([...trimmed].length > NAME_MAX_CHARS) {
    return "Name must be 40 characters or fewer.";
  }
  if ([...trimmed].some((char) => char.charCodeAt(0) < 32)) {
    return "Name contains invalid characters.";
  }
  return null;
}
