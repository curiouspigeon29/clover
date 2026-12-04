type ChromeMissingProps = {
  onLocate: () => void;
};

export function ChromeMissing({ onLocate }: ChromeMissingProps) {
  return (
    <div className="mb-5 flex items-center justify-between gap-3 rounded-[16px] bg-raised px-4 py-3">
      <p className="text-[14px] text-ink-dim">Chrome not found</p>
      <button type="button" onClick={onLocate} className="btn-pill btn-pill-primary shrink-0">
        Locate
      </button>
    </div>
  );
}
