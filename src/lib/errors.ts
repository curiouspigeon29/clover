import type { AppError } from "../types/profile";

export function asAppError(error: unknown): AppError {
  if (typeof error === "string") {
    try {
      const parsed: unknown = JSON.parse(error);
      if (isAppError(parsed)) {
        return parsed;
      }
    } catch {
      return { code: "UNKNOWN", message: error };
    }
    return { code: "UNKNOWN", message: error };
  }

  if (isAppError(error)) {
    return error;
  }

  if (error instanceof Error) {
    return asAppError(error.message);
  }

  return { code: "UNKNOWN", message: "Something went wrong." };
}

function isAppError(value: unknown): value is AppError {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const record = value as Record<string, unknown>;
  return typeof record.code === "string" && typeof record.message === "string";
}
