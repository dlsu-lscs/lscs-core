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
import { hasAsked, lastAsked, workingKeys } from './connection';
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
                The LSCS apps that can ask Core who someone is. Each one has its own key.
              </p>
            </div>
            <Panel
              button={<Button>Add a tool</Button>}
              title="Add a tool"
              description="Next, its page shows you how to connect it."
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
                  <Status tool={tool} />
                  {tool.roles.length > 0 && (
                    <p className="text-sm">
                      Roles: {tool.roles.map(({ code }) => code).join(', ')}
                    </p>
                  )}
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </Load>
  );
}

function Status({ tool }: { tool: Tool }) {
  const asked = lastAsked(tool);
  if (asked) {
    return <p className="text-sm text-muted-foreground">Last asked on {formatDate(asked)}</p>;
  }
  const hasKey = workingKeys(tool).length > 0;
  if (hasAsked(tool)) {
    return (
      <p className="text-sm text-muted-foreground">
        {hasKey ? 'Hasn’t used its new key yet' : 'No working key, so it can’t ask Core anything'}
      </p>
    );
  }
  return (
    <p className="text-sm text-gold-text">
      Finish connecting: {hasKey ? 'it hasn’t asked Core anything yet' : 'it needs a key'}
    </p>
  );
}
