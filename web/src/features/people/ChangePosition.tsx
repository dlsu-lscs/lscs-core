'use client';

import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { CheckFirst } from '@/components/CheckFirst';
import { Load } from '@/components/Load';
import { Panel } from '@/components/Panel';
import { cleanEmail, PersonField } from '@/components/PersonField';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import type { Catalog, Directory, DirectoryOfficer } from '@/lib/api';
import { catalogOptions } from '@/lib/queries';
import { placeOf } from './place';

/** Gives someone a position, or replaces the person who has it. */
export function ChangePosition({
  directory,
  replacing,
  children,
}: {
  directory: Directory;
  replacing?: DirectoryOfficer;
  /** The button that opens it. */
  children: ReactNode;
}) {
  const catalog = useQuery(catalogOptions);
  return (
    <Panel
      button={children}
      title={replacing ? `Replace ${replacing.full_name}` : 'Give someone a position'}
      description="It starts today. Update the officer CSV too, or the next import will undo it."
    >
      {(close) => (
        <Load query={catalog} what="the positions">
          {(loaded) => (
            <PositionForm
              catalog={loaded}
              directory={directory}
              replacing={replacing}
              onDone={close}
            />
          )}
        </Load>
      )}
    </Panel>
  );
}

function PositionForm({
  catalog,
  directory: { officers, members },
  replacing,
  onDone,
}: {
  catalog: Catalog;
  directory: Directory;
  replacing?: DirectoryOfficer;
  onDone: () => void;
}) {
  const [email, setEmail] = useState('');
  const [fullName, setFullName] = useState('');
  const [position, setPosition] = useState(replacing?.position ?? '');
  const [division, setDivision] = useState(replacing?.division ?? '');
  const [committee, setCommittee] = useState(replacing?.committee ?? '');
  const [area, setArea] = useState(replacing?.area ?? '');
  const [alsoEnds, setAlsoEnds] = useState<string[]>([]);

  const address = cleanEmail(email);
  const people = [...members, ...officers];
  const knownName = people.find((person) => person.email === address)?.full_name;
  // Deputy positions end by themselves, together with the position they come with.
  const theirs = officers.filter((o) => o.email === address && o.position !== 'DVP');

  const belongsTo = catalog.positions.find(({ code }) => code === position)?.belongs_to;
  const hasCommittee = belongsTo === 'committee' || belongsTo === 'any';
  // Only AVPs have a specialty, and only some committees have any.
  const areas =
    position === 'AVP' ? catalog.areas.filter(({ parent }) => parent === committee) : [];

  const change = {
    email: address,
    full_name: knownName ? undefined : fullName,
    position,
    division: belongsTo === 'division' ? division : undefined,
    committee: hasCommittee && committee ? committee : undefined,
    area: areas.some(({ code }) => code === area) ? area : undefined,
    ends: [
      ...(replacing ? [replacing.appointment_id] : []),
      ...theirs.map((o) => o.appointment_id).filter((id) => alsoEnds.includes(id)),
    ],
  };
  return (
    <CheckFirst path="/positions" change={change} onDone={onDone}>
      <PersonField people={people} value={email} onChange={setEmail} />
      {address.endsWith('@dlsu.edu.ph') && !knownName && (
        <div className="grid gap-1.5">
          <Label htmlFor="full-name">Full name</Label>
          <Input
            id="full-name"
            required
            aria-describedby="full-name-why"
            value={fullName}
            onChange={(event) => setFullName(event.target.value)}
          />
          <p id="full-name-why" className="text-sm text-muted-foreground">
            They aren’t in this year’s lists. Check the email, because it’s how they sign in.
          </p>
        </div>
      )}
      <Choice
        label="Position"
        value={position}
        onChange={setPosition}
        // Deputies are chosen on their own page.
        options={catalog.positions.filter(({ code }) => code !== 'DVP')}
      />
      {belongsTo === 'division' && (
        <Choice
          label="Division"
          value={division}
          onChange={setDivision}
          options={catalog.divisions}
        />
      )}
      {hasCommittee && (
        <Choice
          label="Committee"
          value={committee}
          onChange={setCommittee}
          options={catalog.committees}
          optional={belongsTo === 'any'}
        />
      )}
      {areas.length > 0 && (
        <Choice label="Area" value={area} onChange={setArea} options={areas} optional />
      )}
      {theirs.length > 0 && (
        <fieldset className="grid gap-2">
          <legend className="mb-2 text-sm font-medium">What they have now that should end</legend>
          {theirs.map((officer) => (
            <label key={officer.appointment_id} className="flex items-start gap-2 text-sm">
              <input
                type="checkbox"
                className="mt-0.5 size-4 accent-primary"
                checked={
                  officer.appointment_id === replacing?.appointment_id ||
                  alsoEnds.includes(officer.appointment_id)
                }
                disabled={officer.appointment_id === replacing?.appointment_id}
                onChange={(event) =>
                  setAlsoEnds((ids) =>
                    event.target.checked
                      ? [...ids, officer.appointment_id]
                      : ids.filter((id) => id !== officer.appointment_id),
                  )
                }
              />
              {officer.position_name}, {placeOf(officer)}
            </label>
          ))}
        </fieldset>
      )}
    </CheckFirst>
  );
}

function Choice({
  label,
  value,
  onChange,
  options,
  optional = false,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: { code: string; name: string }[];
  optional?: boolean;
}) {
  const id = `new-${label.toLowerCase()}`;
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Select
        id={id}
        required={!optional}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      >
        <option value="" disabled={!optional}>
          {optional ? 'None' : 'Choose one'}
        </option>
        {options.map(({ code, name }) => (
          <option key={code} value={code}>
            {name}
          </option>
        ))}
      </Select>
    </div>
  );
}
