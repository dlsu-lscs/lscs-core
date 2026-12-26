import { cn } from 'cn';
import Link from 'next/link';
import type { ReactNode } from 'react';
import type { Catalog, DirectoryOfficer, Me } from '@/lib/api';

/**
 * The President, the four divisions, and their committees. With `officers`, it also shows who leads
 * each one, and links to its people.
 */
export function OrgChart({
  me,
  catalog: { divisions, committees },
  officers,
}: {
  me: Me;
  catalog: Catalog;
  officers?: DirectoryOfficer[];
}) {
  /** Who holds a position in a place, or that nobody does. */
  const leader = (position: string, title: string, isHere: (o: DirectoryOfficer) => boolean) => {
    if (!officers) return null;
    const found = officers.filter((o) => o.position === position && isHere(o));
    if (found.length === 0) return <span className="text-gold-text">No {title} yet</span>;
    return found
      .map((o) => (o.person_id === me.id ? `${o.full_name} (you)` : o.full_name))
      .join(', ');
  };
  return (
    <div className="grid gap-4 @4xl/main:gap-0">
      <div className="rounded-lg border bg-card px-6 py-3 text-center @4xl/main:mx-auto @4xl/main:min-w-64">
        <p className="font-semibold">President</p>
        <p className="text-sm">{leader('PRES', 'President', () => true)}</p>
      </div>
      {/* On wide screens, lines join the President to each division. */}
      <div aria-hidden className="mx-auto hidden h-6 w-px bg-input @4xl/main:block" />
      <ul className="grid gap-4 @lg/main:grid-cols-2 @4xl/main:auto-cols-fr @4xl/main:grid-flow-col @4xl/main:grid-cols-none">
        {divisions.map((division) => (
          <li
            key={division.code}
            className="relative @4xl/main:pt-6 @4xl/main:before:absolute @4xl/main:before:top-0 @4xl/main:before:left-1/2 @4xl/main:before:h-6 @4xl/main:before:w-px @4xl/main:before:bg-input @4xl/main:after:absolute @4xl/main:after:-inset-x-2 @4xl/main:after:top-0 @4xl/main:after:h-px @4xl/main:after:bg-input @4xl/main:first:after:left-1/2 @4xl/main:last:after:right-1/2"
          >
            <div className="h-full overflow-hidden rounded-lg border bg-card">
              <Place
                href={officers && `/people?division=${division.code}`}
                isYours={me.positions.some((p) => p.division === division.code && !p.committee)}
                className="border-b px-4 py-3 @4xl/main:text-center"
              >
                <h3 className="font-semibold">{division.name}</h3>
                <p className="text-sm">
                  {leader('EVP', 'EVP', (o) => o.division === division.code)}
                </p>
              </Place>
              <ul className="grid py-1">
                {committees
                  .filter(({ parent }) => parent === division.code)
                  .map(({ code, name }) => {
                    const isYours = me.positions.some((p) => p.committee === code);
                    const team = officers?.filter((o) => o.committee === code) ?? [];
                    const size = new Set(team.map((o) => o.person_id)).size;
                    return (
                      <li key={code}>
                        <Place
                          href={officers && `/people?committee=${code}`}
                          isYours={isYours}
                          className="px-4 py-2 text-sm"
                        >
                          <p className="font-medium">{name}</p>
                          <div className="flex justify-between gap-3 text-muted-foreground">
                            <p className="min-w-0">
                              {leader('VP', 'VP', (o) => o.committee === code) ??
                                (isYours && 'Your committee')}
                            </p>
                            {officers && (
                              <p className="shrink-0">
                                {size} {size === 1 ? 'officer' : 'officers'}
                              </p>
                            )}
                          </div>
                        </Place>
                      </li>
                    );
                  })}
              </ul>
            </div>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** A division or committee. Yours has the same gold bar as the current page in the sidebar. */
function Place({
  href,
  isYours,
  className,
  children,
}: {
  href?: string;
  isYours: boolean;
  className: string;
  children: ReactNode;
}) {
  const styles = cn(
    'relative block',
    isYours &&
      'bg-accent before:absolute before:inset-y-0 before:left-0 before:w-[3px] before:bg-brand',
    className,
  );
  if (!href) return <div className={styles}>{children}</div>;
  return (
    <Link href={href} className={cn(styles, 'hover:bg-accent focus-visible:-outline-offset-2')}>
      {children}
    </Link>
  );
}
