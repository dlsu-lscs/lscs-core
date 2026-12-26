'use client';

import { useMutation, useQuery } from '@tanstack/react-query';
import { usePathname, useRouter } from 'next/navigation';
import { useEffect, useRef, type CSSProperties, type ReactNode } from 'react';
import { AppSidebar } from '@/components/AppSidebar';
import { Load } from '@/components/Load';
import { Separator } from '@/components/ui/separator';
import { SidebarInset, SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar';
import { ApiError, request } from '@/lib/api';
import { meOptions } from '@/lib/queries';

const SECTIONS = [
  ['/dashboard', 'Dashboard'],
  ['/people', 'People'],
  ['/deputies', 'Deputies'],
  ['/import', 'Import'],
  ['/tools', 'Connected tools'],
  ['/activity', 'Activity'],
] as const;

export function Shell({ children }: { children: ReactNode }) {
  const router = useRouter();
  const pathname = usePathname();
  const query = useQuery(meOptions);
  const isSignedOut = query.error instanceof ApiError && query.error.status === 401;

  useEffect(() => {
    if (isSignedOut) router.replace('/login');
  }, [isSignedOut, router]);

  // Earlier versions kept a copy of the member's details in the browser.
  useEffect(() => localStorage.removeItem('auth-storage'), []);

  // On wide screens the content scrolls inside its panel, so each new page has to start at the
  // top. Focusing it also lets the arrow and Page Down keys scroll it.
  const content = useRef<HTMLDivElement>(null);
  const isReady = Boolean(query.data);
  useEffect(() => {
    content.current?.scrollTo(0, 0);
    content.current?.focus({ preventScroll: true });
  }, [pathname, isReady]);

  const signOut = useMutation({
    mutationFn: () => request('POST', '/auth/logout'),
    // A full page load, so nothing from this session stays in memory.
    onSuccess: () => window.location.assign('/login'),
  });

  if (isSignedOut) return null;
  if (!query.data) {
    return (
      <main className="mx-auto max-w-sm px-4">
        <Load query={query} what="LSCS Core">
          {() => null}
        </Load>
      </main>
    );
  }
  return (
    // The same width as the other LSCS internal tools.
    <SidebarProvider style={{ '--sidebar-width': '18rem' } as CSSProperties}>
      <AppSidebar me={query.data} onSignOut={() => signOut.mutate()} />
      <SidebarInset className="min-w-0 md:h-[calc(100svh-1rem)] md:overflow-hidden">
        <header className="sticky top-0 z-10 flex h-12 shrink-0 items-center gap-2 border-b bg-background px-4 lg:px-6">
          <SidebarTrigger className="-ml-1" />
          <Separator orientation="vertical" className="mx-1 data-[orientation=vertical]:h-4" />
          <span className="font-medium">
            {SECTIONS.find(([path]) => pathname.startsWith(path))?.[1]}
          </span>
        </header>
        {/* Rows keep their full height, or long tables shrink to fit and scroll inside themselves. */}
        <div
          ref={content}
          tabIndex={-1}
          className="@container/main grid min-h-0 min-w-0 flex-1 auto-rows-max content-start gap-6 px-4 py-6 outline-none md:overflow-y-auto lg:px-6"
        >
          {signOut.isError && (
            <p role="alert" className="text-sm font-medium text-destructive">
              We couldn’t sign you out. Please try again.
            </p>
          )}
          {children}
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
