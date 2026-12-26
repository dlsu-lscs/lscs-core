'use client';

import { useQuery } from '@tanstack/react-query';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { Load } from '@/components/Load';
import { Panel } from '@/components/Panel';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import type { Tool } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { toolsOptions } from '@/lib/queries';
import { ToolForm } from './ToolForm';

export function Tools() {
  const router = useRouter();
  return (
    <Load query={useQuery(toolsOptions)} what="the connected tools">
      {(tools) => (
        <>
          <div className="flex flex-wrap items-end justify-between gap-4">
            <div className="grid gap-1">
              <PageTitle>Connected tools</PageTitle>
              <p className="max-w-prose text-muted-foreground">
                The LSCS apps that ask Core who someone is, and what role they have there.
              </p>
            </div>
            <Panel
              button={<Button>Add a tool</Button>}
              title="Add a tool"
              description="Next, you’ll make its key and choose who gets which role."
            >
              {() => <ToolForm onDone={(id) => router.push(`/tools/${id}`)} />}
            </Panel>
          </div>
          {tools.length === 0 ? (
            <p>No tools are connected yet.</p>
          ) : (
            <ul className="grid gap-4 @3xl/main:grid-cols-2">
              {tools.map((tool) => (
                <li
                  key={tool.id}
                  className="grid content-start gap-2 rounded-lg border bg-card p-4 shadow-xs"
                >
                  <Link
                    href={`/tools/${tool.id}`}
                    className="text-lg font-semibold break-words underline-offset-4 hover:underline"
                  >
                    {tool.name}
                  </Link>
                  <p className="text-sm text-muted-foreground">{keyStatus(tool)}</p>
                  <p className="text-sm">
                    {tool.roles.length > 0
                      ? `Roles: ${tool.roles.map(({ code }) => code).join(', ')}`
                      : 'No roles yet'}
                  </p>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </Load>
  );
}

function keyStatus({ keys }: Tool) {
  const working = keys.filter((key) => !key.revoked_at);
  if (working.length === 0) return 'No working key, so it can’t ask Core anything';
  const lastUsed = working
    .flatMap((key) => key.last_used_at ?? [])
    .sort()
    .at(-1);
  return lastUsed ? `Last asked on ${formatDate(lastUsed)}` : 'Hasn’t used its key yet';
}
