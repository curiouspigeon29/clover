type StoreCorruptProps = {
  message: string;
  onReset: () => void;
  onReveal: () => void;
};

export function StoreCorrupt({ message, onReset, onReveal }: StoreCorruptProps) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-5">
      <p className="text-[16px] font-medium tracking-tight">Couldn’t read profiles</p>
      <p className="sr-only">{message}</p>
      <div className="flex gap-2">
        <button type="button" onClick={onReveal} className="btn-pill btn-pill-ghost">
          Reveal backup
        </button>
        <button type="button" onClick={onReset} className="btn-pill btn-pill-primary">
          Reset
        </button>
      </div>
    </div>
  );
}
