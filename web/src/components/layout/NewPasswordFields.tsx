import type { NewPassword } from "../../hooks/useNewPassword";
import { AUTH } from "../../utils/constants";
import { PasswordInput } from "../common/PasswordInput";

/** Password and confirm fields for the setup and sign-up screens. */
export function NewPasswordFields({ newPassword, disabled }: { newPassword: NewPassword; disabled?: boolean }) {
  return (
    <>
      <label className="setup-field">
        Password
        <PasswordInput
          value={newPassword.password}
          onChange={(e) => newPassword.setPassword(e.target.value)}
          autoComplete="new-password"
          placeholder={`At least ${AUTH.minPasswordLength} characters`}
          disabled={disabled}
        />
      </label>

      <label className="setup-field">
        Confirm password
        <PasswordInput
          value={newPassword.confirm}
          onChange={(e) => newPassword.setConfirm(e.target.value)}
          autoComplete="new-password"
          aria-invalid={newPassword.showMismatch}
          disabled={disabled}
        />
      </label>

      {newPassword.showMismatch && <p className="api-key-error">The passwords don't match.</p>}
    </>
  );
}
