'use client';

import { useQuery } from '@tanstack/react-query';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { FiArrowLeft } from 'react-icons/fi';
import { Confirm } from '@/components/Confirm';
import { Load } from '@/components/Load';
import { Panel } from '@/components/Panel';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import type { Tool } from '@/lib/api';
import { toolsOptions } from '@/lib/queries';
import { AccessList } from './AccessList';
import { Keys } from './Keys';
import { Roles } from './Roles';
import { ToolForm } from './ToolForm';

export function ToolDetails({ id }: { id: string }) {
  const router = useRouter();
  return (
    <>
      <Link
        href="/tools"
        className="flex w-fit items-center gap-2 text-sm underline-offset-4 hover:underline"
      >
        <FiArrowLeft aria-hidden />
        All connected tools
      </Link>
      <Load query={useQuery(toolsOptions)} what="this tool">
        {(tools) => {
          const tool = tools.find((one) => one.id === id);
          if (!tool) return <p>This tool isn’t here. It may have been removed.</p>;
          return (
            <>
              <div className="flex flex-wrap items-end justify-between gap-4">
                <div className="grid min-w-0 gap-1">
                  <PageTitle>{tool.name}</PageTitle>
                  <p className="text-muted-foreground">
                    {tool.can_check_members
                      ? 'It can look up officers and regular members.'
                      : 'It can look up officers, and anyone with a role in it.'}
                  </p>
                </div>
                <div className="flex gap-2">
                  <Panel
                    button={
                      <Button variant="outline" size="sm">
                        Change
                      </Button>
                    }
                    title={`Change ${tool.name}`}
                    description="Its keys keep working."
                  >
                    {(close) => <ToolForm tool={tool} onDone={close} />}
                  </Panel>
                  <Confirm
                    button="Remove"
                    variant="outline"
                    about={tool.name}
                    title={`Remove ${tool.name}?`}
                    confirm="Remove tool"
                    path={`/apps/${tool.id}`}
                    onDone={() => router.push('/tools')}
                  >
                    This also removes its roles and everyone’s access to them. Revoke its keys
                    first. The activity page keeps its history.
                  </Confirm>
                </div>
              </div>
              <Keys tool={tool} />
              <OptionalRoles key={tool.id} tool={tool} />
            </>
          );
        }}
      </Load>
    </>
  );
}

/** For tools that let Core decide who gets which role. It starts closed if this one doesn't. */
function OptionalRoles({ tool }: { tool: Tool }) {
  const [isOpen, setIsOpen] = useState(tool.roles.length > 0);
  return (
    <details
      open={isOpen}
      onToggle={(event) => setIsOpen(event.currentTarget.open)}
      className="border-t pt-4"
    >
      <summary className="w-fit cursor-pointer">
        <h2 className="inline text-lg font-semibold">Roles (optional)</h2>
      </summary>
      <div className="mt-3 grid gap-6">
        <Roles tool={tool} />
        {tool.roles.length > 0 && <AccessList tool={tool} />}
      </div>
    </details>
  );
}
