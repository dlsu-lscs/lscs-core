'use client';

import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { ApiError } from '@/lib/api';

/** Loading and error states for anything that loads data. Each page handles its own empty state. */
export function Load<T>({
  query,
  what,
  children,
}: {
  /** From `useQuery` or `useInfiniteQuery`. */
  query: {
    data: T | undefined;
    error: unknown;
    isPending: boolean;
    isError: boolean;
    refetch: () => unknown;
  };
  /** What is loading, such as "your profile". */
  what: string;
  children: (data: T) => ReactNode;
}) {
  if (query.isPending) {
    return (
      <p role="status" className="py-6 text-muted-foreground">
        Loading {what}…
      </p>
    );
  }
  // Keep showing what already loaded if only a refresh failed.
  if (query.isError && query.data === undefined) {
    const { error } = query;
    if (error instanceof ApiError && (error.status === 404 || error.status === 403)) {
      return (
        <p role="alert" className="py-6">
          {error.message}
        </p>
      );
    }
    return (
      <div role="alert" className="flex flex-wrap items-center gap-3 py-6">
        <p>We couldn’t load {what}.</p>
        <Button variant="outline" onClick={() => void query.refetch()}>
          Try again
        </Button>
      </div>
    );
  }
  return children(query.data as T);
}
