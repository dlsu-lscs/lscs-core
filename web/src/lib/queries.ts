import { keepPreviousData, queryOptions, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  get,
  type Catalog,
  type CommitteeDeputies,
  type Directory,
  type Me,
  type YearChoice,
} from './api';

export const meOptions = queryOptions({
  queryKey: ['me'],
  queryFn: () => get<Me>('/auth/me'),
});
export const deputiesOptions = queryOptions({
  queryKey: ['deputies'],
  queryFn: () => get<CommitteeDeputies[]>('/deputies'),
});

export const importYearsOptions = queryOptions({
  queryKey: ['import-years'],
  queryFn: () => get<YearChoice[]>('/imports'),
});

/** The latest officer year, unless another one is chosen. */
export const directoryOptions = (year?: string) =>
  queryOptions({
    queryKey: ['directory', year],
    queryFn: () => get<Directory>(year ? `/directory?year=${year}` : '/directory'),
    placeholderData: keepPreviousData,
  });

export const catalogOptions = queryOptions({
  queryKey: ['catalog'],
  queryFn: () => get<Catalog>('/catalog'),
});

/** Runs a change, then reloads what's on screen. */
export function useAction<T, R>(run: (input: T) => Promise<R>, onDone?: () => void) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: async () => {
      await queryClient.invalidateQueries();
      onDone?.();
    },
  });
}
