import type { AccountResponse } from "../types/AccountResponse";
import type { UpdateUser } from "../types/UpdateUser";
import type { UserId } from "../types/UserId";
import { ENDPOINTS } from "../utils/api";
import { fetchWithAuth } from "../utils/auth";
import { json, noContent } from "../utils/response";

/** Admins only. Newest first. */
export const listUsers = (): Promise<AccountResponse[]> =>
  fetchWithAuth(ENDPOINTS.admin.users()).then(json<AccountResponse[]>);

/** Admins only. Promotes or demotes a user. */
export const updateUser = (id: UserId, body: UpdateUser): Promise<AccountResponse> =>
  fetchWithAuth(ENDPOINTS.admin.user(id), {
    method: "PATCH",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  }).then(json<AccountResponse>);

/** Admins only. Deletes the user and everything they own. */
export const deleteUser = (id: UserId): Promise<void> =>
  fetchWithAuth(ENDPOINTS.admin.user(id), { method: "DELETE" }).then(noContent);
