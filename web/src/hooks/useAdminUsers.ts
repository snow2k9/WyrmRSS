import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { deleteUser, listUsers, updateUser } from "../api/admin";
import type { AccountResponse } from "../types/AccountResponse";
import type { UserId } from "../types/UserId";
import { accountKey } from "./useAccount";

const adminUsersKey = ["admin-users"];

/** Admins only. */
export function useAdminUsers() {
  return useQuery({
    queryKey: adminUsersKey,
    queryFn: listUsers,
  });
}

export function useUpdateUser() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ id, isAdmin }: { id: UserId; isAdmin: boolean }) =>
      updateUser(id, { is_admin: isAdmin }),
    onSuccess: (updated) => {
      qc.invalidateQueries({ queryKey: adminUsersKey });
      // Demoting yourself hides the Admin tabs.
      if (qc.getQueryData<AccountResponse>(accountKey)?.id === updated.id) {
        qc.setQueryData(accountKey, updated);
      }
    },
  });
}

export function useDeleteUser() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (id: UserId) => deleteUser(id),
    onSuccess: () => qc.invalidateQueries({ queryKey: adminUsersKey }),
  });
}
