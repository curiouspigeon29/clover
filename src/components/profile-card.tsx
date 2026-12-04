import * as Dropdown from "@radix-ui/react-dropdown-menu";
import { formatLastLaunched } from "../lib/format";
import type { Profile } from "../types/profile";

type ProfileCardProps = {
  profile: Profile;
  busy?: boolean;
  onLaunch: () => void;
  onStop: () => void;
  onRename: () => void;
  onClone: () => void;
  onDelete: () => void;
};

export function ProfileCard({
  profile,
  busy = false,
  onLaunch,
  onStop,
  onRename,
  onClone,
  onDelete,
}: ProfileCardProps) {
  const meta = [
    profile.running ? "Running" : formatLastLaunched(profile.lastLaunchedAt),
    profile.proxy ? `${profile.proxy.host}:${profile.proxy.port}` : null,
  ]
    .filter(Boolean)
    .join("  ·  ");

  return (
    <article className="flex items-center gap-4 rounded-[12px] px-4 py-3 hover:bg-[#242424]">
      <div className="min-w-0 flex-1">
        <h2 className="truncate text-[14px] font-medium tracking-tight">{profile.name}</h2>
        <p className="mt-0.5 truncate text-[12px] text-ink-dim">{meta}</p>
      </div>
      {profile.running ? (
        <button type="button" disabled={busy} onClick={onStop} className="btn-pill btn-pill-ghost">
          Stop
        </button>
      ) : (
        <button type="button" disabled={busy} onClick={onLaunch} className="btn-pill btn-pill-primary">
          Launch
        </button>
      )}
      <Dropdown.Root>
        <Dropdown.Trigger asChild>
          <button
            type="button"
            aria-label={`More actions for ${profile.name}`}
            className="flex h-[30px] w-[30px] shrink-0 items-center justify-center rounded-[8px] text-[15px] leading-none text-ink-mute hover:bg-[#2a2a2a] hover:text-ink"
          >
            ···
          </button>
        </Dropdown.Trigger>
        <Dropdown.Portal>
          <Dropdown.Content
            align="end"
            sideOffset={6}
            className="z-[80] min-w-[160px] rounded-2xl bg-[#1c1c1c] p-1.5 shadow-[0_16px_48px_rgb(0_0_0_/_0.5)]"
          >
            <Dropdown.Item
              onSelect={onRename}
              className="cursor-default rounded-xl px-3 py-2 text-[14px] outline-none data-[highlighted]:bg-[#2a2a2a]"
            >
              Edit
            </Dropdown.Item>
            <Dropdown.Item
              onSelect={onClone}
              className="cursor-default rounded-xl px-3 py-2 text-[14px] outline-none data-[highlighted]:bg-[#2a2a2a]"
            >
              Duplicate
            </Dropdown.Item>
            <Dropdown.Item
              onSelect={onDelete}
              className="cursor-default rounded-xl px-3 py-2 text-[14px] outline-none data-[highlighted]:bg-[#2a2a2a]"
            >
              Delete
            </Dropdown.Item>
          </Dropdown.Content>
        </Dropdown.Portal>
      </Dropdown.Root>
    </article>
  );
}
