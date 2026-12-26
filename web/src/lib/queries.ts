import {
  infiniteQueryOptions,
  keepPreviousData,
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';
import {
  get,
  type Access,
  type Catalog,
  type Change,
  type CommitteeDeputies,
  type Directory,
  type LoggedRequest,
  type Me,
  type Tool,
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

/** Every connected tool, with its keys, roles, rules and exceptions. */
export const toolsOptions = queryOptions({
  queryKey: ['tools'],
  queryFn: () => get<Tool[]>('/apps'),
});

export const accessOptions = (tool: string) =>
  queryOptions({
    queryKey: ['access', tool],
    queryFn: () => get<Access[]>(`/apps/${tool}/access`),
  });

/** A list that loads one page at a time, newest first. Empty filters are left out. */
const pagesOf = <T extends { id: number }>(
  path: string,
  pageSize: number,
  filters: Record<string, string>,
) =>
  infiniteQueryOptions({
    queryKey: [path, filters],
    queryFn: ({ pageParam }) => {
      const all = { ...filters, before: pageParam };
      const query = new URLSearchParams(Object.entries(all).filter(([, value]) => value));
      return get<T[]>(`${path}?${query}`);
    },
    initialPageParam: '',
    getNextPageParam: (page) =>
      page.length < pageSize ? undefined : String(page[page.length - 1].id),
    placeholderData: keepPreviousData,
  });

export const changesOptions = (app: string) => pagesOf<Change>('/history', 50, { app });
export const requestsOptions = (source: string, problems: boolean) =>
  pagesOf<LoggedRequest>('/logs', 100, { source, problems: problems ? 'true' : '' });

/** Runs a change, then reloads what's on screen. */
export function useAction<T, R>(run: (input: T) => Promise<R>, onDone?: (result: R) => void) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: async (result) => {
      await queryClient.invalidateQueries();
      onDone?.(result);
    },
  });
}
