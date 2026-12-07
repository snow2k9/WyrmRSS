import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { deleteAccount, getAccount, updateFeverPassword, updatePassword } from "../api/account";
import type { DeleteAccount } from "../types/DeleteAccount";
import type { UpdateFeverPassword } from "../types/UpdateFeverPassword";
import type { UpdatePassword } from "../types/UpdatePassword";

export const accountKey = ["account"];

export function useAccount() {
  return useQuery({
    queryKey: accountKey,
    queryFn: getAccount,
    staleTime: Infinity,
  });
}

export function useUpdatePassword() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: UpdatePassword) => updatePassword(body),
    // Setting a first password flips `has_password`.
    onSuccess: () => qc.invalidateQueries({ queryKey: accountKey }),
  });
}

export function useUpdateFeverPassword() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: UpdateFeverPassword) => updateFeverPassword(body),
    // Setting the first Fever password flips `has_fever_password`.
    onSuccess: () => qc.invalidateQueries({ queryKey: accountKey }),
  });
}

export function useDeleteAccount() {
  return useMutation({
    mutationFn: (body: DeleteAccount) => deleteAccount(body),
  });
}
