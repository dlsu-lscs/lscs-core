'use client';

import { useQuery } from '@tanstack/react-query';
import { useId } from 'react';
import { Form } from '@/components/Form';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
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
          <ul className="grid max-w-5xl">
            {committees.map((committee) => (
              <Committee key={committee.committee} {...committee} />
            ))}
          </ul>
        </>
      )}
    </Load>
  );
}

function Committee({ committee, committee_name, deputies, candidates }: CommitteeDeputies) {
  return (
    <li className="grid gap-x-8 gap-y-3 border-t py-5 @3xl/main:grid-cols-[1fr_1.5fr]">
      <div>
        <h2 className="font-semibold">{committee_name}</h2>
        <p className="text-sm text-muted-foreground">
          {deputies.length === 0 ? 'No deputies yet' : `${deputies.length} of ${MOST}`}
        </p>
      </div>
      <div className="grid gap-4">
        {deputies.length > 0 && (
          <ul className="grid gap-3">
            {deputies.map((deputy) => (
              <li key={deputy.person_id} className="flex items-center justify-between gap-4">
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
    </li>
  );
}

function AddDeputy({ committee, candidates }: { committee: string; candidates: Officer[] }) {
  const id = useId();
  return (
    <Form
      submit="Add deputy"
      inline
      onSubmit={({ person_id }) => request('POST', '/deputies', { committee, person_id })}
    >
      <div className="grid min-w-48 flex-1 gap-1.5">
        <Label htmlFor={id}>New deputy</Label>
        <Select id={id} name="person_id" required defaultValue="">
          <option value="" disabled>
            Choose someone
          </option>
          {candidates.map((person) => (
            <option key={person.person_id} value={person.person_id}>
              {person.full_name} ({person.position_name})
            </option>
          ))}
        </Select>
      </div>
    </Form>
  );
}
