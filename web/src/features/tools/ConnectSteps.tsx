import { cn } from 'cn';
import Link from 'next/link';
import { useState, type ReactNode } from 'react';
import { FiCheck } from 'react-icons/fi';
import { Section } from '@/components/Section';
import { apiUrl, type Tool } from '@/lib/api';
import { formatDateTime } from '@/lib/format';
import { AddSettings, type NewKey } from './AddSettings';
import { AskCore } from './AskCore';
import { lastAsked, workingKeys } from './connection';
import { Keys } from './Keys';

/** Everything it takes to connect a tool, from its first key to its first request. */
export function ConnectSteps({
  tool,
  newKey,
  onNewKey,
}: {
  tool: Tool;
  newKey?: NewKey;
  onNewKey: (key?: NewKey) => void;
}) {
  const [hasSaved, setHasSaved] = useState(false);
  const hasKey = workingKeys(tool).length > 0;
  const asked = lastAsked(tool);
  // Core can't see the tool's settings, so step 2 is done when they say so, or once it works.
  const current = asked ? 4 : !hasKey ? 1 : hasSaved && !newKey ? 3 : 2;
  return (
    <Section title={`Connect ${tool.name}`}>
      <ol className="grid max-w-3xl">
        <Step number={1} current={current} title="Make a key">
          <Keys tool={tool} onNewKey={onNewKey} />
        </Step>
        <Step number={2} current={current} title="Add it to the tool’s settings">
          <AddSettings
            newKey={newKey}
            hasKey={hasKey}
            onSaved={() => {
              setHasSaved(true);
              onNewKey(undefined);
            }}
          />
        </Step>
        <Step number={3} current={current} title="Ask Core who someone is">
          <AskCore tool={tool} />
        </Step>
      </ol>
      <div className="grid max-w-3xl gap-3 rounded-lg border bg-card p-4 shadow-xs">
        <p role="status" className="flex items-center gap-3 font-medium">
          {asked ? (
            <>
              <FiCheck aria-hidden className="size-5 shrink-0 text-gold-text" />
              Connected. {tool.name} asked Core on {formatDateTime(asked)}.
            </>
          ) : hasKey ? (
            <>
              <span
                aria-hidden
                className="size-2.5 shrink-0 rounded-full bg-brand motion-safe:animate-pulse"
              />
              Waiting for {tool.name} to ask Core something
            </>
          ) : (
            'Not connected yet. Start by making a key.'
          )}
        </p>
        {hasKey && !asked && <WhatToCheck />}
      </div>
    </Section>
  );
}

function WhatToCheck() {
  return (
    <div className="grid gap-2 text-sm text-muted-foreground">
      <p>Sign in to the tool, or do whatever runs the code. This page updates by itself.</p>
      <p>Nothing after that? Check these:</p>
      <ul className="grid list-disc gap-1 pl-5">
        <li>The tool was restarted after its settings changed.</li>
        <li>
          Its address for Core is exactly <code className="break-words">{apiUrl()}</code>.
        </li>
        <li>
          The key is right. If it’s wrong, <strong>Unknown key</strong> shows up on the{' '}
          <Link href="/activity" className="text-foreground underline underline-offset-4">
            Activity
          </Link>{' '}
          page, under Requests.
        </li>
      </ul>
    </div>
  );
}

function Step({
  number,
  current,
  title,
  children,
}: {
  number: number;
  current: number;
  title: string;
  children: ReactNode;
}) {
  const isDone = number < current;
  const isCurrent = number === current;
  return (
    <li
      aria-current={isCurrent ? 'step' : undefined}
      className="group grid grid-cols-[2rem_minmax(0,1fr)] gap-x-3 sm:gap-x-4"
    >
      <div aria-hidden className="grid grid-rows-[2rem_1fr] justify-items-center gap-2">
        <span
          className={cn(
            'grid size-8 place-items-center rounded-full border text-sm font-semibold text-muted-foreground',
            isDone && 'border-brand text-gold-text',
            isCurrent && 'border-brand bg-brand text-black',
          )}
        >
          {isDone ? <FiCheck className="size-4" /> : number}
        </span>
        <span className="w-px bg-border group-last:hidden" />
      </div>
      <div className="grid gap-3 pb-8">
        <h3 className="flex min-h-8 items-center font-semibold">
          {title}
          {isDone && <span className="sr-only"> (done)</span>}
        </h3>
        {children}
      </div>
    </li>
  );
}
