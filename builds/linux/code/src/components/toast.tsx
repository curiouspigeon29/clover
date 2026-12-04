export type ToastMessage = {
  id: string;
  text: string;
};

export function ToastStack({
  toasts,
  onDismiss,
}: {
  toasts: ToastMessage[];
  onDismiss: (id: string) => void;
}) {
  if (toasts.length === 0) {
    return null;
  }

  return (
    <div className="absolute inset-x-0 bottom-6 z-50 flex flex-col items-center gap-2">
      {toasts.map((toast) => (
        <button
          key={toast.id}
          type="button"
          onClick={() => onDismiss(toast.id)}
          className="rounded-full bg-[#1c1c1c] px-4 py-2.5 text-[13px] text-ink shadow-[0_12px_32px_rgb(0_0_0_/_0.4)]"
        >
          {toast.text}
        </button>
      ))}
    </div>
  );
}
