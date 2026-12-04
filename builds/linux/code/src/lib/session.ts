import { PROXY_SCHEMES, type ProxyConfig, type ProxyScheme } from "../types/profile";

export const USER_AGENT_MAX_CHARS = 512;

export function normalizeUserAgent(value: string): string | null {
  const trimmed = value.trim();
  return trimmed.length === 0 ? null : trimmed;
}

export function validateUserAgent(value: string): string | null {
  const normalized = normalizeUserAgent(value);
  if (!normalized) {
    return null;
  }
  if ([...normalized].length > USER_AGENT_MAX_CHARS) {
    return "User agent must be 512 characters or fewer.";
  }
  if ([...normalized].some((char) => char.charCodeAt(0) < 32)) {
    return "User agent contains invalid characters.";
  }
  return null;
}

export function isProxyScheme(value: string): value is ProxyScheme {
  return (PROXY_SCHEMES as readonly string[]).includes(value);
}

export function emptyProxy(): ProxyConfig {
  return {
    scheme: "http",
    host: "",
    port: 8080,
    username: null,
    password: null,
  };
}

export function formatProxyLine(proxy: ProxyConfig | null): string {
  if (!proxy || proxy.host.trim().length === 0) {
    return "";
  }
  const host = proxy.host.trim();
  if (proxy.username) {
    return `${host}:${proxy.port}:${proxy.username}:${proxy.password ?? ""}`;
  }
  return `${host}:${proxy.port}`;
}

export function parseProxyLine(
  raw: string,
  fallbackScheme: ProxyScheme = "http",
): { proxy: ProxyConfig } | { error: string } | { empty: true } {
  const trimmed = raw.trim().replace(/^['"]|['"]$/g, "");
  if (trimmed.length === 0) {
    return { empty: true };
  }

  let scheme: ProxyScheme = fallbackScheme;
  let rest = trimmed;

  const schemeSplit = rest.split("://");
  if (schemeSplit.length === 2) {
    const maybeScheme = schemeSplit[0]?.toLowerCase();
    const remainder = schemeSplit[1];
    if (!maybeScheme || remainder === undefined) {
      return { error: "Proxy string looks invalid." };
    }
    if (!isProxyScheme(maybeScheme)) {
      return { error: "Proxy must be http, https, or socks5." };
    }
    scheme = maybeScheme;
    rest = remainder;
  }

  const at = rest.lastIndexOf("@");
  if (at >= 0) {
    const userinfo = rest.slice(0, at);
    const hostport = rest.slice(at + 1);
    const colon = userinfo.indexOf(":");
    const username = colon === -1 ? userinfo : userinfo.slice(0, colon);
    const password = colon === -1 ? "" : userinfo.slice(colon + 1);
    const parsedHost = parseHostPort(hostport);
    if ("error" in parsedHost) {
      return parsedHost;
    }
    return {
      proxy: {
        scheme,
        host: parsedHost.host,
        port: parsedHost.port,
        username: username || null,
        password: password || null,
      },
    };
  }

  const parts = rest.split(":");
  if (parts.length === 2) {
    const parsedHost = parseHostPort(rest);
    if ("error" in parsedHost) {
      return parsedHost;
    }
    return {
      proxy: {
        scheme,
        host: parsedHost.host,
        port: parsedHost.port,
        username: null,
        password: null,
      },
    };
  }

  if (parts.length >= 4) {
    const host = parts[0]?.trim() ?? "";
    const portRaw = parts[1]?.trim() ?? "";
    const password = parts[parts.length - 1] ?? "";
    const username = parts.slice(2, -1).join(":");
    const port = Number.parseInt(portRaw, 10);
    if (!host) {
      return { error: "Proxy host is required." };
    }
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      return { error: "Proxy port must be between 1 and 65535." };
    }
    return {
      proxy: {
        scheme,
        host,
        port,
        username: username || null,
        password: password || null,
      },
    };
  }

  if (parts.length === 3) {
    const host = parts[0]?.trim() ?? "";
    const port = Number.parseInt(parts[1] ?? "", 10);
    const username = parts[2] ?? "";
    if (!host || !Number.isInteger(port) || port < 1 || port > 65535) {
      return { error: "Use host:port:user:pass" };
    }
    return {
      proxy: {
        scheme,
        host,
        port,
        username: username || null,
        password: null,
      },
    };
  }

  return { error: "Use host:port:user:pass" };
}

function parseHostPort(value: string): { host: string; port: number } | { error: string } {
  const colon = value.lastIndexOf(":");
  if (colon <= 0) {
    return { error: "Use host:port:user:pass" };
  }
  const host = value.slice(0, colon).trim();
  const port = Number.parseInt(value.slice(colon + 1), 10);
  if (!host) {
    return { error: "Proxy host is required." };
  }
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    return { error: "Proxy port must be between 1 and 65535." };
  }
  return { host, port };
}

export function normalizeProxy(proxy: ProxyConfig): ProxyConfig | null {
  if (proxy.host.trim().length === 0) {
    return null;
  }
  return {
    scheme: proxy.scheme,
    host: proxy.host.trim(),
    port: proxy.port,
    username: proxy.username?.trim() ? proxy.username.trim() : null,
    password: proxy.password?.trim() ? proxy.password.trim() : null,
  };
}

export function validateProxy(proxy: ProxyConfig): string | null {
  if (proxy.host.trim().length === 0) {
    return null;
  }
  if (!Number.isInteger(proxy.port) || proxy.port < 1 || proxy.port > 65535) {
    return "Proxy port must be between 1 and 65535.";
  }
  if (/[\s/]/.test(proxy.host.trim())) {
    return "Proxy host looks invalid.";
  }
  if (!proxy.username?.trim() && proxy.password?.trim()) {
    return "Proxy password needs a username.";
  }
  return null;
}

export function proxyFromLine(
  line: string,
  scheme: ProxyScheme,
): { proxy: ProxyConfig | null; error: string | null } {
  const parsed = parseProxyLine(line, scheme);
  if ("empty" in parsed) {
    return { proxy: null, error: null };
  }
  if ("error" in parsed) {
    return { proxy: null, error: parsed.error };
  }
  return { proxy: parsed.proxy, error: validateProxy(parsed.proxy) };
}

function parsedProxy(text: string): ProxyConfig | null {
  const parsed = parseProxyLine(text);
  return "proxy" in parsed ? parsed.proxy : null;
}

export function splitPastedProfile(raw: string): {
  name: string | null;
  proxy: ProxyConfig | null;
} {
  const text = raw.replace(/^\uFEFF/, "").trim().replace(/^['"]+|['"]+$/g, "");
  if (!text) {
    return { name: null, proxy: null };
  }

  const lines = text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0);

  if (lines.length >= 2) {
    const first = lines[0] ?? "";
    const rest = lines.slice(1).join(" ");
    const restProxy = parsedProxy(rest);
    const firstProxy = parsedProxy(first);
    if (restProxy && !firstProxy) {
      return { name: first, proxy: restProxy };
    }
    if (firstProxy && !restProxy) {
      return { name: rest, proxy: firstProxy };
    }
    if (firstProxy) {
      return { name: null, proxy: firstProxy };
    }
  }

  for (const splitter of [/\t+/, /\s*\|\s*/]) {
    const parts = text.split(splitter).map((part) => part.trim()).filter(Boolean);
    if (parts.length === 2) {
      const left = parts[0] ?? "";
      const right = parts[1] ?? "";
      const leftProxy = parsedProxy(left);
      const rightProxy = parsedProxy(right);
      if (rightProxy && !leftProxy) {
        return { name: left, proxy: rightProxy };
      }
      if (leftProxy && !rightProxy) {
        return { name: right, proxy: leftProxy };
      }
    }
  }

  const whole = parsedProxy(text);
  if (whole) {
    return { name: null, proxy: whole };
  }

  const space = text.search(/\s+/);
  if (space > 0) {
    const maybeName = text.slice(0, space).trim();
    const maybeProxy = text.slice(space).trim();
    const proxy = parsedProxy(maybeProxy);
    if (proxy && maybeName.length > 0 && maybeName.length <= 40 && !maybeName.includes(":")) {
      return { name: maybeName, proxy };
    }
  }

  return { name: text, proxy: null };
}
