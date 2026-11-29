import { useState } from "react";
import { TbShieldDown, TbShieldUp, TbTrash } from "react-icons/tb";
import { useAccount } from "../../hooks/useAccount";
import { useAdminUsers, useDeleteUser, useUpdateUser } from "../../hooks/useAdminUsers";
import type { AccountResponse } from "../../types/AccountResponse";

function formatJoined(iso: string): string {
  return new Date(iso).toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });
}

function signInMethods(user: AccountResponse): string {
  const methods = [];
  if (user.has_password) methods.push("Password");
  if (user.oidc_linked) methods.push("OIDC");
  return methods.join(" · ");
}

type Confirming = "delete" | "demote-self" | null;

function UserRow({ user, isSelf, isOnlyAdmin }: { user: AccountResponse; isSelf: boolean; isOnlyAdmin: boolean }) {
  const [confirming, setConfirming] = useState<Confirming>(null);
  const update = useUpdateUser();
  const remove = useDeleteUser();
  const error = update.error ?? remove.error;
  // The server refuses it too, this only explains why up front.
  const cantDemote = isSelf && isOnlyAdmin;

  function setAdmin(isAdmin: boolean) {
    update.mutate({ id: user.id, isAdmin }, { onSuccess: () => setConfirming(null) });
  }

  function handleDemote() {
    if (cantDemote) return;
    if (isSelf) setConfirming("demote-self");
    else setAdmin(false);
  }

  return (
    <>
      <div className={`settings-table-row${confirming ? " editing" : ""}`}>
        <span className="settings-table-title" title={user.username}>
          {user.username}
          {isSelf && <span className="users-self"> (you)</span>}
        </span>
        <span className="settings-table-badge">
          <span className="user-role">{user.is_admin ? "admin" : "user"}</span>
        </span>
        <span className="settings-table-url">{signInMethods(user)}</span>
        <span className="settings-table-meta">{formatJoined(user.created_at)}</span>
        <div className="settings-table-actions">
          {user.is_admin ? (
            <button
              className={`settings-table-btn${cantDemote ? " users-btn-unavailable" : ""}`}
              onClick={handleDemote}
              aria-disabled={cantDemote}
              title={cantDemote ? "You're the only admin" : "Remove admin"}
            >
              <TbShieldDown />
            </button>
          ) : (
            <button className="settings-table-btn" onClick={() => setAdmin(true)} title="Make admin">
              <TbShieldUp />
            </button>
          )}
          {/* You delete your own account from the Account section. */}
          {!isSelf && (
            <button
              className={`settings-table-btn settings-table-btn-delete${confirming === "delete" ? " active" : ""}`}
              onClick={() => setConfirming((c) => (c === "delete" ? null : "delete"))}
              title="Delete"
            >
              <TbTrash />
            </button>
          )}
        </div>
      </div>
      {confirming === "delete" && (
        <div className="settings-table-edit users-confirm">
          <p>Delete {user.username} and all their feeds, folders, webhooks and saved posts? This can't be undone.</p>
          <div className="settings-form-actions">
            <button className="btn btn-primary" onClick={() => remove.mutate(user.id)} disabled={remove.isPending}>
              {remove.isPending ? "Deleting…" : "Delete"}
            </button>
            <button className="btn btn-ghost" onClick={() => setConfirming(null)}>
              Cancel
            </button>
          </div>
        </div>
      )}
      {confirming === "demote-self" && (
        <div className="settings-table-edit users-confirm">
          <p>Remove your admin role? You'll lose access to the admin settings.</p>
          <div className="settings-form-actions">
            <button className="btn btn-primary" onClick={() => setAdmin(false)} disabled={update.isPending}>
              Remove admin
            </button>
            <button className="btn btn-ghost" onClick={() => setConfirming(null)}>
              Cancel
            </button>
          </div>
        </div>
      )}
      {error && (
        <div className="settings-table-edit">
          <span className="settings-status settings-status-err" role="alert">
            {error.message}
          </span>
        </div>
      )}
    </>
  );
}

export function Users() {
  const { data: users, isLoading } = useAdminUsers();
  const { data: account } = useAccount();
  const [search, setSearch] = useState("");

  if (isLoading) return <div className="pane-empty">Loading…</div>;

  const adminCount = (users ?? []).filter((u) => u.is_admin).length;
  const query = search.toLowerCase();
  const filtered = (users ?? []).filter((u) => u.username.includes(query));

  return (
    <div className="settings-table-wrap">
      <div className="settings-table-toolbar">
        <input
          className="settings-table-search"
          placeholder="Search users…"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
      </div>
      <div className="settings-table users-table">
        <div className="settings-table-header">
          <span className="settings-table-title">Username</span>
          <span className="settings-table-badge">Role</span>
          <span className="settings-table-url">Sign-in</span>
          <span className="settings-table-meta">Joined</span>
          <span className="settings-table-actions" />
        </div>
        {filtered.map((user) => (
          <UserRow key={user.id} user={user} isSelf={user.id === account?.id} isOnlyAdmin={adminCount === 1} />
        ))}
        {filtered.length === 0 && <div className="pane-empty">No users match.</div>}
      </div>
    </div>
  );
}
