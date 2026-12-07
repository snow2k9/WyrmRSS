import type { ReactNode } from "react";
import { TbToggleLeft, TbToggleRightFilled } from "react-icons/tb";

interface Props {
  children: ReactNode;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  title?: string;
}

/** Label on the left, toggle icon on the right, backed by a visually hidden checkbox. */
export function ToggleOption({ children, checked, onChange, disabled, title }: Props) {
  return (
    <label className="toggle-option" title={title}>
      {children}
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      {checked ? <TbToggleRightFilled aria-hidden /> : <TbToggleLeft aria-hidden />}
    </label>
  );
}
