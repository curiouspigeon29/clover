import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { ChromeStatus, Profile, ProfileDraft } from "../types/profile";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    throw new Error("Open Clover in the desktop window, not the browser.");
  }
  return invoke<T>(command, args);
}

export async function listProfiles(): Promise<Profile[]> {
  return call<Profile[]>("list_profiles");
}

export async function createProfile(draft: ProfileDraft): Promise<Profile> {
  return call<Profile>("create_profile", { draft });
}

export async function updateProfile(id: string, draft: ProfileDraft): Promise<Profile> {
  return call<Profile>("update_profile", { id, draft });
}

export async function cloneProfile(id: string): Promise<Profile> {
  return call<Profile>("clone_profile", { id });
}

export async function deleteProfile(id: string): Promise<void> {
  await call("delete_profile", { id });
}

export async function resetStore(): Promise<Profile[]> {
  return call<Profile[]>("reset_store");
}

export async function chromeStatus(): Promise<ChromeStatus> {
  return call<ChromeStatus>("chrome_status");
}

export async function setChromePath(path: string): Promise<ChromeStatus> {
  return call<ChromeStatus>("set_chrome_path", { path });
}

export async function launchProfile(id: string): Promise<void> {
  await call("launch_profile", { id });
}

export async function stopProfile(id: string): Promise<void> {
  await call("stop_profile", { id });
}

export async function revealDataDir(): Promise<void> {
  await call("reveal_data_dir");
}

export async function pickChromeBinary(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    title: "Locate Google Chrome",
  });
  if (typeof selected === "string") {
    return selected;
  }
  return null;
}

export function onProfilesChanged(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return Promise.resolve(() => undefined);
  }
  return listen("profiles-changed", () => {
    handler();
  });
}

export function onMenuCommand(handler: (id: string) => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return Promise.resolve(() => undefined);
  }
  return listen<string>("clover-menu", (event) => {
    handler(event.payload);
  });
}
