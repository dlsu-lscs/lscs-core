'use client';

import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import { Tabs } from '@/components/Tabs';
import { Select } from '@/components/ui/select';
import { isDirectoryAdmin } from '@/lib/access';
import type { Directory, DirectoryMember } from '@/lib/api';
import { directoryOptions, meOptions } from '@/lib/queries';
import { ChangePosition } from './ChangePosition';
import { CorrectEmail } from './CorrectEmail';
import { EndPosition } from './EndPosition';
import { Members } from './Members';
import { Officers } from './Officers';

export function People({ place }: { place: string }) {
  const [year, setYear] = useState<string>();
  return (
    <Load query={useQuery(directoryOptions(year))} what="the officers and members">
      {(directory) => (
        <>
          <div className="flex flex-wrap items-end justify-between gap-4">
            <PageTitle>People</PageTitle>
            <Select
              aria-label="Officer year"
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
          {/* A new year starts over, because its committees can be different. */}
          <Lists key={directory.year.id} directory={directory} place={place} />
        </>
      )}
    </Load>
  );
}

function Lists({ directory, place }: { directory: Directory; place: string }) {
  const { year, years, officers, members, vacancies } = directory;
  const me = useQuery(meOptions).data;
  // Earlier years can't be changed.
  const canChange = me !== undefined && isDirectoryAdmin(me) && year.id === years[0].id;
  // Nobody corrects their own, because it's how they sign in.
  const correctEmail = (person: DirectoryMember) =>
    canChange && person.person_id !== me.id && <CorrectEmail person={person} />;
  const [list, setList] = useState<'officers' | 'members'>('officers');
  const officerCount = new Set(officers.map((officer) => officer.person_id)).size;
  return (
    <>
      <Tabs
        label="List"
        value={list}
        onChange={setList}
        tabs={[
          ['officers', `Officers (${officerCount})`],
          ['members', `Members (${members.length})`],
        ]}
        action={
          canChange &&
          list === 'officers' && (
            <ChangePosition directory={directory}>
              <Button>Give someone a position</Button>
            </ChangePosition>
          )
        }
      />
      {list === 'officers' ? (
        <Officers
          officers={officers}
          vacancies={vacancies}
          place={place}
          correctEmail={correctEmail}
          actions={
            canChange
              ? (officer) =>
                  // Nobody changes their own position, and deputies are on their own page.
                  officer.person_id !== me.id &&
                  officer.position !== 'DVP' && (
                    // Lines the first button's words up with the heading.
                    <div className="-ml-3 flex">
                      <ChangePosition directory={directory} replacing={officer}>
                        <Button variant="ghost" size="sm">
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
        <Members members={members} correctEmail={correctEmail} />
      )}
    </>
  );
}
