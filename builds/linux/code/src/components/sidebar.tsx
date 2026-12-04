import { useEffect, useImperativeHandle, useRef, type Ref } from "react";

type SidebarProps = {
  query: string;
  onQueryChange: (value: string) => void;
  searchRef?: Ref<{ focus: () => void }>;
};

export function Sidebar({
  query,
  onQueryChange,
  searchRef,
}: SidebarProps) {
  const inputRef = useRef<HTMLInputElement>(null);

  useImperativeHandle(searchRef, () => ({
    focus() {
      inputRef.current?.focus();
    },
  }));

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key !== "/" || event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }
      const target = event.target;
      if (target instanceof HTMLElement) {
        const tag = target.tagName;
        if (tag === "INPUT" || tag === "TEXTAREA" || target.isContentEditable) {
          return;
        }
      }
      event.preventDefault();
      inputRef.current?.focus();
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <aside className="flex w-[260px] shrink-0 flex-col bg-panel">
      <div className="h-[52px]" data-tauri-drag-region />
      <div className="px-3">
        <label className="flex h-10 items-center gap-2 rounded-full bg-[#0c0c0c] px-3.5">
          <input
            ref={inputRef}
            value={query}
            onChange={(event) => onQueryChange(event.target.value)}
            placeholder="Search"
            className="w-full bg-transparent text-[13px] text-ink outline-none placeholder:text-ink-mute"
          />
          <kbd className="flex h-6 min-w-6 items-center justify-center rounded-md bg-[#1f1f1f] px-1.5 text-[12px] text-ink-dim">
            /
          </kbd>
        </label>
      </div>
      <div className="flex-1" />
    </aside>
  );
}
