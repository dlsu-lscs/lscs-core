'use client';

import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { isDirectoryAdmin } from '@/lib/access';
import type { Directory } from '@/lib/api';
import { directoryOptions, meOptions } from '@/lib/queries';
import { ChangePosition } from './ChangePosition';
import { EndPosition } from './EndPosition';
import { Members } from './Members';
import { Officers } from './Officers';

export function People() {
  const [year, setYear] = useState<string>();
  return (
    <Load query={useQuery(directoryOptions(year))} what="the officers and members">
      {(directory) => (
        <>
          <div className="flex flex-wrap items-end justify-between gap-4">
            <div className="grid gap-1">
              <PageTitle>People</PageTitle>
              <p className="text-muted-foreground">Who’s in LSCS, by officer year.</p>
            </div>
            <div className="grid gap-1.5">
              <Label htmlFor="year">Officer year</Label>
              <Select
                id="year"
                value={directory.year.id}
                onChange={(event) => setYear(event.target.value)}
              >
                {directory.years.map(({ id, name }) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
              </Select>
            </div>
          </div>
          {/* A new year starts with empty filters, because its committees can be different. */}
          <Lists key={directory.year.id} directory={directory} />
        </>
      )}
    </Load>
  );
}

function Lists({ directory }: { directory: Directory }) {
  const { year, years, officers, members, vacancies } = directory;
  const me = useQuery(meOptions).data;
  // Earlier years can't be changed.
  const canChange = me !== undefined && isDirectoryAdmin(me) && year.id === years[0].id;
  const [list, setList] = useState<'officers' | 'members'>('officers');
  const officerCount = new Set(officers.map((officer) => officer.person_id)).size;
  const tabs = [
    ['officers', 'Officers', officerCount],
    ['members', 'Members', members.length],
  ] as const;
  return (
    <>
      <div role="group" aria-label="List" className="flex flex-wrap gap-2">
        {tabs.map(([key, label, count]) => (
          <Button
            key={key}
            variant="outline"
            aria-pressed={list === key}
            className="aria-pressed:border-brand aria-pressed:text-gold-text dark:aria-pressed:border-brand"
            onClick={() => setList(key)}
          >
            {label} ({count})
          </Button>
        ))}
      </div>
      {canChange && list === 'officers' && (
        <div>
          <ChangePosition directory={directory}>
            <Button>Give someone a position</Button>
          </ChangePosition>
        </div>
      )}
      {list === 'officers' ? (
        <Officers
          officers={officers}
          vacancies={vacancies}
          actions={
            canChange
              ? (officer) =>
                  // Nobody changes their own position, and deputies are on their own page.
                  officer.person_id !== me.id &&
                  officer.position !== 'DVP' && (
                    <div className="flex gap-2">
                      <ChangePosition directory={directory} replacing={officer}>
                        <Button variant="outline" size="sm">
                          Replace<span className="sr-only"> {officer.full_name}</span>
                        </Button>
                      </ChangePosition>
                      <EndPosition officer={officer} />
                    </div>
                  )
              : undefined
          }
        />
      ) : (
        <Members members={members} />
      )}
    </>
  );
}
