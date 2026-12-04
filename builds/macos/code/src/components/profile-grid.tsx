import { useMemo, useState } from "react";
import type { Profile } from "../types/profile";
import { ProfileCard } from "./profile-card";

const PAGE_SIZE = 10;

type ProfileGridProps = {
  profiles: Profile[];
  busyId: string | null;
  onLaunch: (profile: Profile) => void;
  onStop: (profile: Profile) => void;
  onRename: (profile: Profile) => void;
  onClone: (profile: Profile) => void;
  onDelete: (profile: Profile) => void;
};

export function ProfileGrid({
  profiles,
  busyId,
  onLaunch,
  onStop,
  onRename,
  onClone,
  onDelete,
}: ProfileGridProps) {
  const [page, setPage] = useState(0);
  const pageCount = Math.max(1, Math.ceil(profiles.length / PAGE_SIZE));
  const current = Math.min(page, pageCount - 1);
  const visible = useMemo(
    () => profiles.slice(current * PAGE_SIZE, current * PAGE_SIZE + PAGE_SIZE),
    [profiles, current],
  );

  return (
    <div className="flex flex-col gap-3">
      <div className="rounded-[16px] bg-[#1c1c1c] p-1.5">
        {visible.map((profile) => (
          <ProfileCard
            key={profile.id}
            profile={profile}
            busy={busyId === profile.id}
            onLaunch={() => onLaunch(profile)}
            onStop={() => onStop(profile)}
            onRename={() => onRename(profile)}
            onClone={() => onClone(profile)}
            onDelete={() => onDelete(profile)}
          />
        ))}
      </div>
      {pageCount > 1 ? (
        <div className="flex items-center justify-center gap-4 py-1">
          <button
            type="button"
            disabled={current === 0}
            onClick={() => setPage(current - 1)}
            className="text-[13px] text-ink-dim disabled:text-ink-mute hover:text-ink disabled:hover:text-ink-mute"
          >
            Prev
          </button>
          <span className="text-[12px] tabular-nums text-ink-mute">
            {current + 1} / {pageCount}
          </span>
          <button
            type="button"
            disabled={current >= pageCount - 1}
            onClick={() => setPage(current + 1)}
            className="text-[13px] text-ink-dim disabled:text-ink-mute hover:text-ink disabled:hover:text-ink-mute"
          >
            Next
          </button>
        </div>
      ) : null}
    </div>
  );
}
