interface Props {
  message: string;
  confirmLabel: string;
  pending?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

/** Confirmation that expands below the action it confirms. */
export function ConfirmPanel({ message, confirmLabel, pending, onConfirm, onCancel }: Props) {
  return (
    <div className="confirm-panel">
      <p>{message}</p>
      <div className="settings-form-actions">
        <button type="button" className="btn btn-primary" onClick={onConfirm} disabled={pending}>
          {confirmLabel}
        </button>
        <button type="button" className="btn btn-ghost" onClick={onCancel}>
          Cancel
        </button>
      </div>
    </div>
  );
}
