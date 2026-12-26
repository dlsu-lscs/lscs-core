import type { InfiniteData, UseInfiniteQueryResult } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { FormError } from '@/components/Form';
import { Load } from '@/components/Load';
import { Button } from '@/components/ui/button';

/** A list that loads older items when asked. */
export function Pages<T>({
  query,
  what,
  empty,
  children,
}: {
  query: UseInfiniteQueryResult<InfiniteData<T[]>>;
  what: string;
  empty: string;
  children: (items: T[]) => ReactNode;
}) {
  return (
    <Load query={query} what={what}>
      {({ pages }) => {
        const items = pages.flat();
        if (items.length === 0) return <p>{empty}</p>;
        return (
          <>
            {children(items)}
            {query.isFetchNextPageError && <FormError error={query.error} />}
            {query.hasNextPage && (
              <div>
                <Button
                  variant="outline"
                  disabled={query.isFetchingNextPage}
                  onClick={() => void query.fetchNextPage()}
                >
                  {query.isFetchingNextPage ? 'Loading…' : 'Show older'}
                </Button>
              </div>
            )}
          </>
        );
      }}
    </Load>
  );
}
