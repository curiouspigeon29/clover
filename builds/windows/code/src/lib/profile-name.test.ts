import { describe, expect, it } from "vitest";
import { PROFILE_COLORS } from "../types/profile";
import { isProfileColor } from "./colors";
import { validateProfileName } from "./profile-name";

describe("validateProfileName", () => {
  it("rejects blank names", () => {
    expect(validateProfileName("   ")).toBe("Name is required.");
  });

  it("rejects names longer than 40 characters", () => {
    expect(validateProfileName("a".repeat(41))).toBe(
      "Name must be 40 characters or fewer.",
    );
  });

  it("accepts a trimmed name", () => {
    expect(validateProfileName("  Work  ")).toBeNull();
  });
});

describe("profile colors", () => {
  it("exposes eight tokens", () => {
    expect(PROFILE_COLORS).toHaveLength(8);
    expect(isProfileColor("sage")).toBe(true);
    expect(isProfileColor("neon")).toBe(false);
  });
});
