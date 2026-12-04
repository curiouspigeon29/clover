export const PROFILE_COLORS = [
  "sage",
  "moss",
  "fern",
  "mist",
  "slate",
  "sand",
  "bloom",
  "dusk",
] as const;

export type ProfileColor = (typeof PROFILE_COLORS)[number];

export const PROXY_SCHEMES = ["http", "https", "socks5"] as const;

export type ProxyScheme = (typeof PROXY_SCHEMES)[number];

export type ProxyConfig = {
  scheme: ProxyScheme;
  host: string;
  port: number;
  username: string | null;
  password: string | null;
};

export type ProfileDraft = {
  name: string;
  color: ProfileColor;
  userAgent: string | null;
  proxy: ProxyConfig | null;
};

export type Profile = ProfileDraft & {
  id: string;
  createdAt: string;
  lastLaunchedAt: string | null;
  running: boolean;
};

export type ChromeStatus = {
  found: boolean;
  path: string | null;
};

export type AppError = {
  code: string;
  message: string;
};
