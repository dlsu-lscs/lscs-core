'use client';

import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import type { Directory } from '@/lib/api';
import { directoryOptions } from '@/lib/queries';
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

function Lists({ directory: { officers, members, vacancies } }: { directory: Directory }) {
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
      {list === 'officers' ? (
        <Officers officers={officers} vacancies={vacancies} />
      ) : (
        <Members members={members} />
      )}
    </>
  );
}
