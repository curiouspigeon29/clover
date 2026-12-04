import * as Dialog from "@radix-ui/react-dialog";
import { useEffect, useMemo, useState, type ClipboardEvent, type FormEvent } from "react";
import { validateProfileName } from "../lib/profile-name";
import { formatProxyLine, parseProxyLine, proxyFromLine, splitPastedProfile } from "../lib/session";
import {
  PROXY_SCHEMES,
  type ProfileColor,
  type ProfileDraft,
  type ProxyConfig,
  type ProxyScheme,
} from "../types/profile";

const SCHEME_LABEL: Record<ProxyScheme, string> = {
  http: "HTTP",
  https: "HTTPS",
  socks5: "SOCKS5",
};

type ProfileEditorProps = {
  open: boolean;
  mode: "create" | "edit";
  initialName?: string;
  initialColor?: ProfileColor;
  initialUserAgent?: string | null;
  initialProxy?: ProxyConfig | null;
  running?: boolean;
  busy?: boolean;
  onOpenChange: (open: boolean) => void;
  onSubmit: (draft: ProfileDraft) => Promise<void>;
};

export function ProfileEditor({
  open,
  mode,
  initialName = "",
  initialColor = "fern",
  initialUserAgent = null,
  initialProxy = null,
  running = false,
  busy = false,
  onOpenChange,
  onSubmit,
}: ProfileEditorProps) {
  const [name, setName] = useState(initialName);
  const [proxyOpen, setProxyOpen] = useState(initialProxy !== null);
  const [proxyScheme, setProxyScheme] = useState<ProxyScheme>(
    initialProxy?.scheme ?? "http",
  );
  const [proxyLine, setProxyLine] = useState(formatProxyLine(initialProxy));
  const [error, setError] = useState<string | null>(null);
  const parsedPreview = useMemo(() => {
    if (!proxyOpen) {
      return null;
    }
    const parsed = parseProxyLine(proxyLine, proxyScheme);
    return "proxy" in parsed ? parsed.proxy : null;
  }, [proxyOpen, proxyLine, proxyScheme]);

  useEffect(() => {
    if (open) {
      setName(initialName);
      setProxyOpen(initialProxy !== null);
      setProxyScheme(initialProxy?.scheme ?? "http");
      setProxyLine(formatProxyLine(initialProxy));
      setError(null);
    }
  }, [open, initialName, initialColor, initialUserAgent, initialProxy]);

  function applyPaste(text: string, into: "name" | "proxy"): boolean {
    const split = splitPastedProfile(text);
    if (!split.proxy && into === "name") {
      return false;
    }
    if (split.name) {
      setName(split.name);
    }
    if (split.proxy) {
      setProxyOpen(true);
      setProxyScheme(split.proxy.scheme);
      setProxyLine(formatProxyLine(split.proxy));
    } else if (into === "proxy") {
      return false;
    }
    return Boolean(split.proxy);
  }

  function onPasteName(event: ClipboardEvent<HTMLInputElement>) {
    const text = event.clipboardData.getData("text");
    if (applyPaste(text, "name")) {
      event.preventDefault();
    }
  }

  function onPasteProxy(event: ClipboardEvent<HTMLInputElement>) {
    const text = event.clipboardData.getData("text");
    if (applyPaste(text, "proxy")) {
      event.preventDefault();
    }
  }

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    const nameProblem = validateProfileName(name);
    if (nameProblem) {
      setError(nameProblem);
      return;
    }
    const parsedProxy = proxyOpen
      ? proxyFromLine(proxyLine, proxyScheme)
      : { proxy: null, error: null };
    if (parsedProxy.error) {
      setError(parsedProxy.error);
      return;
    }
    setError(null);
    await onSubmit({
      name: name.trim(),
      color: initialColor,
      userAgent: initialUserAgent,
      proxy: parsedProxy.proxy,
    });
  }

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 bg-black/60" />
        <Dialog.Content className="fixed top-1/2 left-1/2 w-[min(92vw,440px)] -translate-x-1/2 -translate-y-1/2 rounded-[22px] bg-[#1c1c1c] p-5 shadow-[0_24px_64px_rgb(0_0_0_/_0.55)] outline-none">
          <form className="flex flex-col gap-4" onSubmit={(e) => void handleSubmit(e)}>
            <Dialog.Title className="text-[15px] font-medium tracking-tight">
              {mode === "create" ? "New profile" : "Edit profile"}
            </Dialog.Title>
            <Dialog.Description className="sr-only">
              Name and optional proxy.
            </Dialog.Description>
            <label className="flex flex-col gap-1.5">
              <span className="text-[12px] text-ink-dim">Name</span>
              <input
                autoFocus
                value={name}
                onChange={(event) => setName(event.target.value)}
                onPaste={onPasteName}
                className="field"
                placeholder="Work"
                autoComplete="off"
                spellCheck={false}
              />
            </label>
            <div className="overflow-hidden rounded-[16px] bg-[#141414]">
              <div className="flex h-[44px] items-center justify-between px-3.5">
                <span className="text-[13px] text-ink">Proxy</span>
                <button
                  type="button"
                  role="switch"
                  aria-checked={proxyOpen}
                  aria-label="Use proxy"
                  className="switch"
                  onClick={() => {
                    const next = !proxyOpen;
                    setProxyOpen(next);
                    if (!next) {
                      setProxyLine("");
                    }
                  }}
                >
                  <span className="switch-knob" />
                </button>
              </div>
              {proxyOpen ? (
                <div className="border-t border-white/[0.04] px-2.5 pb-2.5 pt-2">
                  <div className="scheme-tabs">
                    {PROXY_SCHEMES.map((scheme) => (
                      <button
                        key={scheme}
                        type="button"
                        data-active={scheme === proxyScheme}
                        className="scheme-tab"
                        onClick={() => setProxyScheme(scheme)}
                      >
                        {SCHEME_LABEL[scheme]}
                      </button>
                    ))}
                  </div>
                  <input
                    value={proxyLine}
                    onChange={(event) => {
                      const value = event.target.value;
                      setProxyLine(value);
                      const parsed = parseProxyLine(value, proxyScheme);
                      if ("proxy" in parsed) {
                        setProxyScheme(parsed.proxy.scheme);
                      }
                    }}
                    onPaste={onPasteProxy}
                    className="mt-2 h-[38px] w-full rounded-[10px] bg-[#0c0c0c] px-3 font-mono text-[12.5px] tracking-tight text-ink outline-none placeholder:text-ink-mute"
                    placeholder="host:port:user:pass"
                    autoComplete="off"
                    spellCheck={false}
                  />
                  {parsedPreview ? (
                    <div className="mt-2 overflow-hidden rounded-[10px] bg-[#0c0c0c]">
                      {(
                        [
                          { label: "Host", value: parsedPreview.host },
                          { label: "Port", value: String(parsedPreview.port) },
                          parsedPreview.username
                            ? { label: "User", value: parsedPreview.username }
                            : null,
                          parsedPreview.password
                            ? { label: "Pass", value: "••••••••" }
                            : null,
                        ] as Array<{ label: string; value: string } | null>
                      )
                        .filter((row): row is { label: string; value: string } => row !== null)
                        .map((row, index, rows) => (
                          <div
                            key={row.label}
                            className={`flex items-center justify-between gap-4 px-3 py-[9px] ${
                              index < rows.length - 1 ? "border-b border-white/[0.04]" : ""
                            }`}
                          >
                            <span className="text-[11px] text-ink-mute">{row.label}</span>
                            <span className="min-w-0 truncate font-mono text-[12px] text-ink-dim">
                              {row.value}
                            </span>
                          </div>
                        ))}
                    </div>
                  ) : null}
                </div>
              ) : null}
            </div>
            {running ? (
              <p className="text-[12px] text-ink-dim">Stop first to apply proxy changes.</p>
            ) : null}
            {error ? <p className="text-[12px] text-ink-dim">{error}</p> : null}
            <div className="mt-1 flex justify-end gap-2">
              <Dialog.Close asChild>
                <button type="button" className="btn-pill btn-pill-ghost">
                  Close
                </button>
              </Dialog.Close>
              <button type="submit" disabled={busy} className="btn-pill btn-pill-primary">
                {mode === "create" ? "Create" : "Save"}
              </button>
            </div>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
