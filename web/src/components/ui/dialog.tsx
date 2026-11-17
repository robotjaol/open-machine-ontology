import { X } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { Button } from "@/components/ui/button";

type DialogProps = {
  open: boolean;
  title: string;
  onClose: () => void;
  children: ReactNode;
  wide?: boolean;
};

// native dialog, keeps focus
export function Dialog({ open, title, onClose, children, wide }: DialogProps) {
  const ref = useRef<HTMLDialogElement>(null);
  const [mounted, setMounted] = useState(open);

  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    if (open) {
      setMounted(true);
      if (!element.open) element.showModal();
      return;
    }
    if (element.open) element.close();
    // keep content while it fades out
    const timer = setTimeout(() => setMounted(false), 200);
    return () => clearTimeout(timer);
  }, [open]);

  return (
    <dialog
      ref={ref}
      onClose={onClose}
      onClick={(event) => {
        if (event.target === ref.current) onClose();
      }}
      aria-labelledby="dialog-title"
      className={
        "sheet m-auto w-full rounded-2xl border border-line-strong bg-panel p-0 text-ink shadow-[var(--shadow-pop)] " +
        (wide ? "max-w-3xl" : "max-w-md")
      }
    >
      {(open || mounted) && (
        <div className="flex max-h-[85vh] flex-col">
          <header className="flex items-center justify-between border-b border-line px-5 py-3.5">
            <h2 id="dialog-title" className="text-sm font-semibold">
              {title}
            </h2>
            <Button size="iconSm" variant="ghost" onClick={onClose} aria-label="Close dialog" title="Close">
              <X className="size-4" />
            </Button>
          </header>
          <div className="overflow-y-auto p-5">{children}</div>
        </div>
      )}
    </dialog>
  );
}

type ConfirmProps = {
  open: boolean;
  title: string;
  message: string;
  action: string;
  onConfirm: () => void;
  onClose: () => void;
};

// asks before delete
export function ConfirmDialog({ open, title, message, action, onConfirm, onClose }: ConfirmProps) {
  return (
    <Dialog open={open} title={title} onClose={onClose}>
      <p className="mb-5 text-sm text-muted">{message}</p>
      <div className="flex justify-end gap-2">
        <Button onClick={onClose}>Cancel</Button>
        <Button
          variant="primary"
          onClick={() => {
            onConfirm();
            onClose();
          }}
        >
          {action}
        </Button>
      </div>
    </Dialog>
  );
}
