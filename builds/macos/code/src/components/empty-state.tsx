import { Ghost } from "./ghost";

export function EmptyState() {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-5">
      <Ghost />
      <p className="text-[16px] font-medium tracking-tight">There’s nothing here yet</p>
    </div>
  );
}
