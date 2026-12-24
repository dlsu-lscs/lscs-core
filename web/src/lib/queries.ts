import { queryOptions, useMutation, useQueryClient } from '@tanstack/react-query';
import { get, type CommitteeDeputies, type Me } from './api';

export const meOptions = queryOptions({
  queryKey: ['me'],
  queryFn: () => get<Me>('/auth/me'),
});
export const deputiesOptions = queryOptions({
  queryKey: ['deputies'],
  queryFn: () => get<CommitteeDeputies[]>('/deputies'),
});

/** Runs a change, then reloads what's on screen. */
export function useAction<T>(run: (input: T) => Promise<unknown>, onDone?: () => void) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: async () => {
      await queryClient.invalidateQueries();
      onDone?.();
    },
  });
}
