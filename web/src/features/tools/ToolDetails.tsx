'use client';

import { useQuery } from '@tanstack/react-query';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState, type ReactNode } from 'react';
import { FiArrowLeft, FiCheck } from 'react-icons/fi';
import { Confirm } from '@/components/Confirm';
import { Load } from '@/components/Load';
import { Panel } from '@/components/Panel';
import { PageTitle, Section } from '@/components/Section';
import { Button } from '@/components/ui/button';
import type { Tool } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { toolsOptions } from '@/lib/queries';
import { AccessList } from './AccessList';
import { AddSettings, type NewKey } from './AddSettings';
import { AskCore } from './AskCore';
import { isWaiting, lastAsked, workingKeys } from './connection';
import { ConnectSteps } from './ConnectSteps';
import { Keys } from './Keys';
import { Roles } from './Roles';
import { ToolForm } from './ToolForm';

export function ToolDetails({ id }: { id: string }) {
  const router = useRouter();
  // While a new key waits for its first request, this shows it soon after it comes in.
  const query = useQuery({
    ...toolsOptions,
    refetchInterval: ({ state }) => {
      const tool = state.data?.find((one) => one.id === id);
      return tool && isWaiting(tool) ? 5000 : false;
    },
  });
  return (
    <>
      <Link
        href="/tools"
        className="flex w-fit items-center gap-2 text-sm underline-offset-4 hover:underline"
      >
        <FiArrowLeft aria-hidden />
        All connected tools
      </Link>
      <Load query={query} what="this tool">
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
              <Connection key={tool.id} tool={tool} />
              <OptionalRoles key={`${tool.id} roles`} tool={tool} />
            </>
          );
        }}
      </Load>
    </>
  );
}

/** The steps for a tool that's new, or the keys of one that's connected. */
function Connection({ tool }: { tool: Tool }) {
  // Decided once, so the steps don't fold away in front of someone when the first request comes in.
  const [wasConnected] = useState(() => lastAsked(tool) !== undefined);
  const [made, setMade] = useState<NewKey>();
  const newKey = workingKeys(tool).some(({ id }) => id === made?.id) ? made : undefined;
  if (!wasConnected) return <ConnectSteps tool={tool} newKey={newKey} onNewKey={setMade} />;

  const asked = lastAsked(tool);
  return (
    <>
      <p role="status" className="flex items-center gap-2">
        {asked && <FiCheck aria-hidden className="size-5 shrink-0 text-gold-text" />}
        {asked
          ? `Connected. Last asked on ${formatDate(asked)}.`
          : workingKeys(tool).length > 0
            ? 'Its new key hasn’t been used yet.'
            : 'No working key, so it can’t ask Core anything.'}
      </p>
      <Section title="Keys">
        <div className="grid max-w-3xl gap-6">
          <Keys tool={tool} onNewKey={setMade} />
          {newKey && <AddSettings newKey={newKey} hasKey onSaved={() => setMade(undefined)} />}
        </div>
      </Section>
      <Fold title="How to connect">
        <div className="grid max-w-3xl gap-6">
          <div className="grid gap-3">
            <h3 className="font-semibold">Add a key to the tool’s settings</h3>
            <AddSettings hasKey onSaved={() => setMade(undefined)} />
          </div>
          <div className="grid gap-3">
            <h3 className="font-semibold">Ask Core who someone is</h3>
            <AskCore tool={tool} />
          </div>
        </div>
      </Fold>
    </>
  );
}

/** For tools that let Core decide who gets which role. It starts closed if this one doesn't. */
function OptionalRoles({ tool }: { tool: Tool }) {
  return (
    <Fold title="Roles (optional)" startsOpen={tool.roles.length > 0}>
      <Roles tool={tool} />
      {tool.roles.length > 0 && <AccessList tool={tool} />}
    </Fold>
  );
}

function Fold({
  title,
  startsOpen = false,
  children,
}: {
  title: string;
  startsOpen?: boolean;
  children: ReactNode;
}) {
  const [isOpen, setIsOpen] = useState(startsOpen);
  return (
    <details
      open={isOpen}
      onToggle={(event) => setIsOpen(event.currentTarget.open)}
      className="border-t pt-4"
    >
      <summary className="w-fit cursor-pointer">
        <h2 className="inline text-lg font-semibold">{title}</h2>
      </summary>
      <div className="mt-3 grid gap-6">{children}</div>
    </details>
  );
}
