import { queryOptions, useMutation, useQueryClient } from '@tanstack/react-query';
import { get, type ApiKey, type Member } from './api';

export const meOptions = queryOptions({
  queryKey: ['me'],
  queryFn: () => get<Member>('/auth/me'),
  // Each load returns a new photo link, so loading less often stops the photo from flickering.
  staleTime: 5 * 60_000,
});
export const apiKeysOptions = queryOptions({
  queryKey: ['api-keys'],
  queryFn: () => get<ApiKey[]>('/api-keys'),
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
