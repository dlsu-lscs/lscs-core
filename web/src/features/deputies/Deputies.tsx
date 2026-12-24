'use client';

import { useQuery } from '@tanstack/react-query';
import { useId } from 'react';
import { Form } from '@/components/Form';
import { Load } from '@/components/Load';
import { PageTitle, Section } from '@/components/Section';
import { Label } from '@/components/ui/label';
import { request, type CommitteeDeputies, type Officer } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { deputiesOptions } from '@/lib/queries';
import { RemoveDeputy } from './RemoveDeputy';

/** From the constitution. The API enforces it. */
const MOST = 2;

export function Deputies() {
  return (
    <Load query={useQuery(deputiesOptions)} what="deputies">
      {(committees) => (
        <>
          <div className="grid gap-1">
            <PageTitle>Deputy Vice Presidents</PageTitle>
            <p className="max-w-prose text-muted-foreground">
              {committees.length > 0
                ? 'Each committee can have one or two, chosen from its AVPs and trainees. They keep their own position too.'
                : 'Only the President, EVPs and VPs can set deputies.'}
            </p>
          </div>
          <div className="grid gap-6 @3xl/main:grid-cols-2">
            {committees.map((committee) => (
              <Committee key={committee.committee} {...committee} />
            ))}
          </div>
        </>
      )}
    </Load>
  );
}

function Committee({ committee, committee_name, deputies, candidates }: CommitteeDeputies) {
  return (
    <Section title={committee_name}>
      <div className="grid gap-4 rounded-lg border bg-card p-4 shadow-xs">
        {deputies.length === 0 ? (
          <p className="text-muted-foreground">No deputies yet.</p>
        ) : (
          <ul className="grid gap-3">
            {deputies.map((deputy) => (
              <li
                key={deputy.person_id}
                className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2"
              >
                <div className="min-w-0">
                  <p className="font-medium break-words">{deputy.full_name}</p>
                  <p className="text-sm text-muted-foreground">
                    Since {formatDate(deputy.starts_on)}
                  </p>
                </div>
                <RemoveDeputy
                  committee={committee}
                  committeeName={committee_name}
                  deputy={deputy}
                />
              </li>
            ))}
          </ul>
        )}
        {deputies.length < MOST &&
          (candidates.length > 0 ? (
            <AddDeputy committee={committee} candidates={candidates} />
          ) : (
            <p className="text-sm text-muted-foreground">
              There are no AVPs or trainees to choose from.
            </p>
          ))}
      </div>
    </Section>
  );
}

function AddDeputy({ committee, candidates }: { committee: string; candidates: Officer[] }) {
  const id = useId();
  return (
    <Form
      submit="Add deputy"
      onSubmit={({ person_id }) => request('POST', '/deputies', { committee, person_id })}
    >
      <div className="grid gap-1.5">
        <Label htmlFor={id}>New deputy</Label>
        <select
          id={id}
          name="person_id"
          required
          defaultValue=""
          className="h-9 w-full rounded-md border border-input bg-background px-3 text-sm outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
          <option value="" disabled>
            Choose someone
          </option>
          {candidates.map((person) => (
            <option key={person.person_id} value={person.person_id}>
              {person.full_name} ({person.position_name})
            </option>
          ))}
        </select>
      </div>
    </Form>
  );
}
