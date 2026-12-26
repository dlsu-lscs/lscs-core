import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Section } from '@/components/Section';
import type { Change } from '@/lib/api';
import { formatDay, formatTime } from '@/lib/format';
import { changesOptions, toolsOptions } from '@/lib/queries';
import { describeChange } from './describeChange';
import { Filter } from './Filter';
import { Pages } from './Pages';

export function Changes() {
  const [tool, setTool] = useState('');
  const tools = useQuery(toolsOptions).data ?? [];
  return (
    <>
      <Filter
        label="About"
        value={tool}
        onChange={setTool}
        options={[['', 'Everything'], ...tools.map(({ name }): [string, string] => [name, name])]}
      />
      <Pages
        query={useInfiniteQuery(changesOptions(tool))}
        what="the changes"
        empty="Nothing has been changed yet."
      >
        {(changes) =>
          byDay(changes).map(([day, ofDay]) => (
            <Section key={day} title={day}>
              <ul className="grid max-w-3xl">
                {ofDay.map((change) => (
                  <li
                    key={change.id}
                    className="grid grid-cols-[4.5rem_1fr] gap-x-4 border-t py-2.5 text-sm"
                  >
                    <time dateTime={change.at} className="text-muted-foreground tabular-nums">
                      {formatTime(change.at)}
                    </time>
                    <p className="min-w-0 break-words">
                      <span className="font-medium">{change.actor_name}</span>{' '}
                      {describeChange(change)}
                      {change.detail && (
                        <span className="block text-muted-foreground">{change.detail}</span>
                      )}
                    </p>
                  </li>
                ))}
              </ul>
            </Section>
          ))
        }
      </Pages>
    </>
  );
}

/** Splits changes by the day they were made, and keeps their order. */
function byDay(changes: Change[]) {
  const days = new Map<string, Change[]>();
  for (const change of changes) {
    const day = formatDay(change.at);
    days.set(day, [...(days.get(day) ?? []), change]);
  }
  return [...days];
}
