import * as Dialog from "@radix-ui/react-dialog";

type ConfirmDialogProps = {
  open: boolean;
  title: string;
  body?: string;
  confirmLabel: string;
  onConfirm: () => void;
  onOpenChange: (open: boolean) => void;
};

export function ConfirmDialog({
  open,
  title,
  body,
  confirmLabel,
  onConfirm,
  onOpenChange,
}: ConfirmDialogProps) {
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 bg-black/60" />
        <Dialog.Content className="fixed top-1/2 left-1/2 w-[min(92vw,400px)] -translate-x-1/2 -translate-y-1/2 rounded-[24px] bg-[#1c1c1c] p-6 shadow-[0_24px_64px_rgb(0_0_0_/_0.55)] outline-none">
          <Dialog.Title className="text-[16px] font-medium tracking-tight">
            {title}
          </Dialog.Title>
          <Dialog.Description className={body ? "mt-2 text-[14px] text-ink-dim" : "sr-only"}>
            {body || title}
          </Dialog.Description>
          <div className="mt-6 flex justify-end gap-2">
            <Dialog.Close asChild>
              <button type="button" className="btn-pill btn-pill-ghost">
                Close
              </button>
            </Dialog.Close>
            <button type="button" onClick={onConfirm} className="btn-pill btn-pill-primary">
              {confirmLabel}
            </button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
