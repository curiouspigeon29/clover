import { useCallback, useEffect, useRef, useState } from "react";
import { ChromeMissing } from "./components/chrome-missing";
import { ConfirmDialog } from "./components/confirm-dialog";
import { EmptyState } from "./components/empty-state";
import { ProfileEditor } from "./components/profile-editor";
import { ProfileGrid } from "./components/profile-grid";
import { Sidebar } from "./components/sidebar";
import { StoreCorrupt } from "./components/store-corrupt";
import { ToastStack, type ToastMessage } from "./components/toast";
import { isProfileColor } from "./lib/colors";
import { asAppError } from "./lib/errors";
import {
  chromeStatus,
  cloneProfile,
  createProfile,
  deleteProfile,
  launchProfile,
  listProfiles,
  onMenuCommand,
  onProfilesChanged,
  pickChromeBinary,
  resetStore,
  revealDataDir,
  setChromePath,
  stopProfile,
  updateProfile,
} from "./lib/tauri";
import type { ChromeStatus, Profile, ProfileColor, ProfileDraft } from "./types/profile";

type EditorState = { mode: "create" } | { mode: "edit"; profile: Profile } | null;

export default function App() {
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [chrome, setChrome] = useState<ChromeStatus | null>(null);
  const [editor, setEditor] = useState<EditorState>(null);
  const [pendingDelete, setPendingDelete] = useState<Profile | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [toasts, setToasts] = useState<ToastMessage[]>([]);
  const [storeError, setStoreError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const toastSeq = useRef(0);
  const search = useRef<{ focus: () => void }>(null);

  const toast = useCallback((text: string) => {
    toastSeq.current += 1;
    const id = `${Date.now()}-${toastSeq.current}`;
    setToasts((current) => [...current, { id, text }]);
    window.setTimeout(() => {
      setToasts((current) => current.filter((item) => item.id !== id));
    }, 4000);
  }, []);

  const refresh = useCallback(async () => {
    try {
      const [nextProfiles, nextChrome] = await Promise.all([
        listProfiles(),
        chromeStatus(),
      ]);
      setProfiles(nextProfiles);
      setChrome(nextChrome);
      setStoreError(null);
    } catch (error) {
      const parsed = asAppError(error);
      if (parsed.code === "STORE_CORRUPT") {
        setStoreError(parsed.message);
        return;
      }
      toast(parsed.message);
    }
  }, [toast]);

  useEffect(() => {
    void refresh();
    let unlistenChanged: (() => void) | undefined;
    let unlistenMenu: (() => void) | undefined;
    void onProfilesChanged(() => {
      void refresh();
    }).then((fn) => {
      unlistenChanged = fn;
    });
    void onMenuCommand((id) => {
      if (id === "new-profile") {
        setEditor({ mode: "create" });
      }
      if (id === "search") {
        search.current?.focus();
      }
    }).then((fn) => {
      unlistenMenu = fn;
    });
    return () => {
      unlistenChanged?.();
      unlistenMenu?.();
    };
  }, [refresh]);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      const meta = event.metaKey || event.ctrlKey;
      if (meta && event.key.toLowerCase() === "n") {
        event.preventDefault();
        setEditor({ mode: "create" });
      }
      if (meta && event.key.toLowerCase() === "f") {
        event.preventDefault();
        search.current?.focus();
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  async function handleCreate(draft: ProfileDraft) {
    setSaving(true);
    try {
      await createProfile(draft);
      setEditor(null);
      await refresh();
    } catch (error) {
      toast(asAppError(error).message);
    } finally {
      setSaving(false);
    }
  }

  async function handleEdit(draft: ProfileDraft) {
    if (editor?.mode !== "edit") {
      return;
    }
    setSaving(true);
    try {
      await updateProfile(editor.profile.id, draft);
      setEditor(null);
      await refresh();
    } catch (error) {
      toast(asAppError(error).message);
    } finally {
      setSaving(false);
    }
  }

  async function handleLaunch(profile: Profile) {
    if (chrome && !chrome.found) {
      toast("Locate Google Chrome.");
      return;
    }
    setBusyId(profile.id);
    try {
      await launchProfile(profile.id);
      await refresh();
    } catch (error) {
      toast(asAppError(error).message);
    } finally {
      setBusyId(null);
    }
  }

  async function handleStop(profile: Profile) {
    setBusyId(profile.id);
    try {
      await stopProfile(profile.id);
      await refresh();
    } catch (error) {
      toast(asAppError(error).message);
    } finally {
      setBusyId(null);
    }
  }

  async function handleClone(profile: Profile) {
    setBusyId(profile.id);
    try {
      await cloneProfile(profile.id);
      await refresh();
    } catch (error) {
      toast(asAppError(error).message);
    } finally {
      setBusyId(null);
    }
  }

  async function handleDelete() {
    if (!pendingDelete) {
      return;
    }
    const id = pendingDelete.id;
    setPendingDelete(null);
    setBusyId(id);
    try {
      await deleteProfile(id);
      await refresh();
    } catch (error) {
      toast(asAppError(error).message);
    } finally {
      setBusyId(null);
    }
  }

  async function handleLocateChrome() {
    const path = await pickChromeBinary();
    if (!path) {
      return;
    }
    try {
      const status = await setChromePath(path);
      setChrome(status);
      if (status.found) {
        toast("Chrome is ready.");
      }
    } catch (error) {
      toast(asAppError(error).message);
    }
  }

  async function handleResetStore() {
    try {
      const next = await resetStore();
      setProfiles(next);
      setStoreError(null);
    } catch (error) {
      toast(asAppError(error).message);
    }
  }

  async function handleReveal() {
    try {
      await revealDataDir();
    } catch (error) {
      toast(asAppError(error).message);
    }
  }

  const editorColor: ProfileColor =
    editor?.mode === "edit" && isProfileColor(editor.profile.color)
      ? editor.profile.color
      : "fern";

  const visibleProfiles = profiles.filter((profile) =>
    profile.name.toLowerCase().includes(query.trim().toLowerCase()),
  );

  return (
    <div className="relative flex h-full overflow-hidden bg-canvas text-ink">
      <Sidebar
        query={query}
        onQueryChange={setQuery}
        searchRef={search}
      />
      <main className="flex min-w-0 flex-1 flex-col">
        <header
          className="flex h-16 items-center justify-between px-7"
          data-tauri-drag-region
        >
          <h1 className="text-[16px] font-medium tracking-tight">Profiles</h1>
          <button
            type="button"
            onClick={() => setEditor({ mode: "create" })}
            className="btn-pill btn-pill-primary"
          >
            New profile
          </button>
        </header>
        <div className="min-h-0 flex-1 overflow-auto px-7 py-5">
          {storeError ? (
            <StoreCorrupt
              message={storeError}
              onReset={() => void handleResetStore()}
              onReveal={() => void handleReveal()}
            />
          ) : (
            <>
              {chrome && !chrome.found ? (
                <ChromeMissing onLocate={() => void handleLocateChrome()} />
              ) : null}
              {profiles.length === 0 ? (
                <EmptyState />
              ) : visibleProfiles.length === 0 ? (
                <div className="flex h-full flex-col items-center justify-center gap-2">
                  <p className="text-[16px] font-medium tracking-tight">No matches</p>
                  <p className="text-[14px] text-ink-dim">Nothing matches “{query.trim()}”</p>
                </div>
              ) : (
                <ProfileGrid
                  key={query.trim().toLowerCase()}
                  profiles={visibleProfiles}
                  busyId={busyId}
                  onLaunch={(profile) => void handleLaunch(profile)}
                  onStop={(profile) => void handleStop(profile)}
                  onRename={(profile) => setEditor({ mode: "edit", profile })}
                  onClone={(profile) => void handleClone(profile)}
                  onDelete={setPendingDelete}
                />
              )}
            </>
          )}
        </div>
      </main>
      <ProfileEditor
        open={editor !== null}
        mode={editor?.mode ?? "create"}
        initialName={editor?.mode === "edit" ? editor.profile.name : ""}
        initialColor={editorColor}
        initialUserAgent={editor?.mode === "edit" ? editor.profile.userAgent : null}
        initialProxy={editor?.mode === "edit" ? editor.profile.proxy : null}
        running={editor?.mode === "edit" ? editor.profile.running : false}
        busy={saving}
        onOpenChange={(open) => {
          if (!open) {
            setEditor(null);
          }
        }}
        onSubmit={editor?.mode === "edit" ? handleEdit : handleCreate}
      />
      <ConfirmDialog
        open={pendingDelete !== null}
        title={pendingDelete ? `Delete “${pendingDelete.name}”?` : "Delete profile?"}
        body=""
        confirmLabel="Delete"
        onOpenChange={(open) => {
          if (!open) {
            setPendingDelete(null);
          }
        }}
        onConfirm={() => void handleDelete()}
      />
      <ToastStack
        toasts={toasts}
        onDismiss={(id) => setToasts((current) => current.filter((item) => item.id !== id))}
      />
    </div>
  );
}
