import { describe, expect, it } from "vitest";
import {
  normalizeProxy,
  parseProxyLine,
  splitPastedProfile,
  validateProxy,
  validateUserAgent,
} from "./session";

describe("validateUserAgent", () => {
  it("allows an empty value", () => {
    expect(validateUserAgent("  ")).toBeNull();
  });

  it("rejects a very long value", () => {
    expect(validateUserAgent("a".repeat(513))).toBe(
      "User agent must be 512 characters or fewer.",
    );
  });
});

describe("parseProxyLine", () => {
  it("parses host:port:user:pass provider strings", () => {
    const parsed = parseProxyLine(
      "resi-bridge-us.rainproxy.io:1111:us1si7gmae5-country-US-time-1440-session-hzulp37h:0hnx8i0nqdyn",
    );
    expect(parsed).toEqual({
      proxy: {
        scheme: "http",
        host: "resi-bridge-us.rainproxy.io",
        port: 1111,
        username: "us1si7gmae5-country-US-time-1440-session-hzulp37h",
        password: "0hnx8i0nqdyn",
      },
    });
  });

  it("parses user:pass@host:port", () => {
    const parsed = parseProxyLine("user:secret@10.0.0.1:8080", "socks5");
    expect(parsed).toEqual({
      proxy: {
        scheme: "socks5",
        host: "10.0.0.1",
        port: 8080,
        username: "user",
        password: "secret",
      },
    });
  });
});

describe("splitPastedProfile", () => {
  const rain =
    "resi-bridge-us.rainproxy.io:1111:us1si7gmae5-country-US-time-1440-session-hzulp37h:0hnx8i0nqdyn";

  it("treats a provider string as proxy only", () => {
    expect(splitPastedProfile(rain)).toEqual({
      name: null,
      proxy: {
        scheme: "http",
        host: "resi-bridge-us.rainproxy.io",
        port: 1111,
        username: "us1si7gmae5-country-US-time-1440-session-hzulp37h",
        password: "0hnx8i0nqdyn",
      },
    });
  });

  it("splits a name and proxy on two lines", () => {
    const split = splitPastedProfile(`Work\n${rain}`);
    expect(split.name).toBe("Work");
    expect(split.proxy?.host).toBe("resi-bridge-us.rainproxy.io");
  });

  it("keeps a plain name", () => {
    expect(splitPastedProfile("Work")).toEqual({ name: "Work", proxy: null });
  });
});

describe("validateProxy", () => {
  it("ignores an empty host", () => {
    expect(
      validateProxy({
        scheme: "http",
        host: "",
        port: 8080,
        username: null,
        password: null,
      }),
    ).toBeNull();
    expect(
      normalizeProxy({
        scheme: "http",
        host: "  ",
        port: 8080,
        username: null,
        password: null,
      }),
    ).toBeNull();
  });

  it("rejects a bad port and a password without username", () => {
    expect(
      validateProxy({
        scheme: "http",
        host: "127.0.0.1",
        port: 0,
        username: null,
        password: null,
      }),
    ).toBe("Proxy port must be between 1 and 65535.");
    expect(
      validateProxy({
        scheme: "http",
        host: "127.0.0.1",
        port: 8080,
        username: null,
        password: "secret",
      }),
    ).toBe("Proxy password needs a username.");
  });
});
