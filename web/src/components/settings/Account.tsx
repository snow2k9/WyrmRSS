import { type SubmitEvent, useContext, useState } from "react";
import i18n from "../../i18n";
import { Trans } from "react-i18next";
import { startOidcLink } from "../../api/auth";
import { AuthContext } from "../../context/AuthContext";
import { useAccount, useDeleteAccount, useUpdatePassword } from "../../hooks/useAccount";
import { useNewPassword } from "../../hooks/useNewPassword";
import type { AccountResponse } from "../../types/AccountResponse";
import { AUTH } from "../../utils/constants";
import { PasswordInput } from "../common/PasswordInput";

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : i18n.t("settings.account.fallback_error")};

function PasswordForm({ hasPassword }: { hasPassword: boolean }) {
  const { mutate, isPending, error, isSuccess, reset } = useUpdatePassword();
  const [currentPassword, setCurrentPassword] = useState("");
  const newPassword = useNewPassword();

  const ready = (!hasPassword || currentPassword !== "") && newPassword.ready;

  function handleSubmit(e: SubmitEvent<HTMLFormElement>) {
    e.preventDefault();
    if (!ready || isPending) return;
    mutate(
      { current_password: hasPassword ? currentPassword : undefined, new_password: newPassword.password },
      {
        onSuccess: () => {
          setCurrentPassword("");
          newPassword.clear();
        },
      },
    );
  }

  return (
    <form className="settings-section account-form" onSubmit={handleSubmit} onChange={() => isSuccess && reset()}>
      <h2 className="settings-section-title">{hasPassword ? i18n.t("settings.account.change_password") : i18n.t("settings.account.set_password")}</h2>
      {!hasPassword && (
        <p className="settings-hint">{i18n.t("settings.account.password_hint")}</p>
      )}
      {hasPassword && (
        <div className="settings-field">
          <label>{i18n.t("settings.account.current_password")}</label>
          <PasswordInput
            value={currentPassword}
            onChange={(e) => setCurrentPassword(e.target.value)}
            autoComplete="current-password"
          />
        </div>
      )}
      <div className="settings-field">
        <label>{i18n.t("settings.account.new_password")}</label>
        <PasswordInput
          value={newPassword.password}
          onChange={(e) => newPassword.setPassword(e.target.value)}
          autoComplete="new-password"
          placeholder={i18n.t("settings.account.new_password_placeholder",{ length: AUTH.minPasswordLength })}
        />
      </div>
      <div className="settings-field">
        <label>{i18n.t("settings.account.confirm_new_password")}</label>
        <PasswordInput
          value={newPassword.confirm}
          onChange={(e) => newPassword.setConfirm(e.target.value)}
          autoComplete="new-password"
          aria-invalid={newPassword.showMismatch}
        />
      </div>
      <div className="settings-form-actions">
        <button type="submit" className="btn btn-primary" disabled={!ready || isPending}>
          {isPending ? i18n.t("settings.account.saving") : hasPassword ? i18n.t("settings.account.change_password") : i18n.t("settings.account.set_password")}
        </button>
      </div>
      <div className="account-form-status">
        {newPassword.showMismatch && <p className="settings-status settings-status-err">{i18n.t("settings.account.password_mismatch")}</p>}
        {error && <p className="settings-status settings-status-err" role="alert">{errorMessage(error)}</p>}
        {isSuccess && <p className="settings-status settings-status-ok">{i18n.t("settings.account.password_saved")}</p>}
      </div>
    </form>
  );
}

function DeleteAccountForm({ account }: { account: AccountResponse }) {
  const { mutate, isPending, error } = useDeleteAccount();
  const [confirmation, setConfirmation] = useState("");

  function handleSubmit(e: SubmitEvent<HTMLFormElement>) {
    e.preventDefault();
    if (confirmation === "" || isPending) return;
    const body = account.has_password ? { password: confirmation } : { username: confirmation };
    // Go home to land on the sign-in screen, the response already cleared the session cookie.
    mutate(body, { onSuccess: () => window.location.assign("/") });
  }

  return (
    <form className="settings-section account-form" onSubmit={handleSubmit}>
      <h2 className="settings-section-title">{i18n.t("settings.account.delete_account")}</h2>
      <p className="settings-hint">
        {i18n.t("settings.account.delete_hint")}
      </p>
      <div className="settings-field">
        <label>{account.has_password ? i18n.t("settings.account.delete_password") : i18n.t("settings.account.delete_username_confirm",{ username: account.username }) }</label>
        <input
          type={account.has_password ? "password" : "text"}
          value={confirmation}
          onChange={(e) => setConfirmation(e.target.value)}
          autoComplete={account.has_password ? "current-password" : "off"}
        />
      </div>
      <div className="settings-form-actions">
        <button type="submit" className="btn" disabled={confirmation === "" || isPending}>
          {isPending ? i18n.t("settings.account.deleting") : i18n.t("settings.account.delete_account")}
        </button>
      </div>
      <div className="account-form-status">
        {error && <p className="settings-status settings-status-err" role="alert">{errorMessage(error)}</p>}
      </div>
    </form>
  );
}

function OidcLink({ linked }: { linked: boolean }) {
  const { linkError } = useContext(AuthContext);

  return (
    <div className="settings-section account-form">
      <h2 className="settings-section-title">{i18n.t("settings.account.oidc_title")}</h2>
      <p className="settings-hint">
        {linked
          ? i18n.t("settings.account.oidc_linked_hint")
          : i18n.t("settings.account.oidc_link_hint")}
      </p>
      <div className="settings-form-actions">
        <button
          type="button"
          className="btn"
          onClick={() => startOidcLink("/settings?tab=account")}
        >
          {linked ? i18n.t("settings.account.oidc_link_differnt") : i18n.t("settings.account.oidc_link")}
        </button>
      </div>
      <div className="account-form-status">
        {linkError && <p className="settings-status settings-status-err" role="alert">{linkError}</p>}
      </div>
    </div>
  );
}

export function Account() {
  const { signOut, methods } = useContext(AuthContext);
  const { data: account, isLoading } = useAccount();
  const [signOutError, setSignOutError] = useState(false);
  const [signingOut, setSigningOut] = useState(false);

  async function handleSignOut() {
    setSigningOut(true);
    setSignOutError(false);
    try {
      await signOut();
    } catch {
      setSignOutError(true);
      setSigningOut(false);
    }
  }

  if (isLoading) return <div className="pane-empty">{i18n.t("settings.account.loading")}</div>;

  return (
    <section className="settings-section">
      <h2 className="settings-section-title">{i18n.t("settings.account.account")}</h2>
      {account && (
        <p className="account-signed-in">
          <Trans i18nKey="settings.account.signed_in" values={{ username: account.username }} components={{strong: <strong />}} />{account.is_admin && " (admin)"}
        </p>
      )}
      <div className="settings-form-actions">
        <button className="btn" disabled={signingOut} onClick={handleSignOut}>
          {signingOut ? i18n.t("settings.account.signing_out") : i18n.t("settings.account.sign_out")}
        </button>
        {signOutError && <span className="settings-status settings-status-err" role="alert">{i18n.t("settings.account.sign_out_failed")}</span>}
      </div>

      {account && <PasswordForm hasPassword={account.has_password} />}
      {account && methods.includes("oidc") && <OidcLink linked={account.oidc_linked} />}
      {account && <DeleteAccountForm account={account} />}
    </section>
  );
}
