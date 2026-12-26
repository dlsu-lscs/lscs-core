'use client';

import { useMutation, useQuery } from '@tanstack/react-query';
import { useState, type FormEvent, type ReactNode } from 'react';
import { FormError } from '@/components/Form';
import { Load } from '@/components/Load';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from '@/components/ui/sheet';
import {
  request,
  type Catalog,
  type Directory,
  type DirectoryOfficer,
  type Effect,
} from '@/lib/api';
import { catalogOptions, useAction } from '@/lib/queries';
import { EffectSummary } from './EffectSummary';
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
  const [isOpen, setIsOpen] = useState(false);
  const catalog = useQuery({ ...catalogOptions, enabled: isOpen });
  return (
    <Sheet open={isOpen} onOpenChange={setIsOpen}>
      <SheetTrigger asChild>{children}</SheetTrigger>
      <SheetContent className="w-full overflow-y-auto sm:max-w-md">
        <SheetHeader>
          <SheetTitle>
            {replacing ? `Replace ${replacing.full_name}` : 'Give someone a position'}
          </SheetTitle>
          <SheetDescription>
            It starts today. Update the officer CSV too, or the next import will undo it.
          </SheetDescription>
        </SheetHeader>
        <div className="px-4 pb-4">
          <Load query={catalog} what="the positions">
            {(loaded) => (
              <PositionForm
                catalog={loaded}
                directory={directory}
                replacing={replacing}
                onDone={() => setIsOpen(false)}
              />
            )}
          </Load>
        </div>
      </SheetContent>
    </Sheet>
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

  const address = email.trim().toLowerCase();
  const people = new Map([...members, ...officers].map((p) => [p.email, p.full_name]));
  const knownName = people.get(address);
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
  // What was last checked. Any difference means it has to be checked again.
  const key = JSON.stringify(change);
  const [checked, setChecked] = useState('');
  const check = useMutation({
    mutationFn: () => request<Effect>('POST', '/positions?preview=true', change),
  });
  const save = useAction(() => request<Effect>('POST', '/positions', change), onDone);
  const isChecked = checked === key;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    setChecked(key);
    save.reset();
    check.mutate();
  };
  return (
    <form onSubmit={submit} className="grid gap-4">
      <div className="grid gap-1.5">
        <Label htmlFor="person">DLSU email</Label>
        <Input
          id="person"
          type="email"
          list="people"
          required
          autoComplete="off"
          aria-describedby="person-name"
          value={email}
          onChange={(event) => setEmail(event.target.value)}
        />
        <datalist id="people">
          {[...people].map(([address, name]) => (
            <option key={address} value={address}>
              {name}
            </option>
          ))}
        </datalist>
        <p id="person-name" className="text-sm text-muted-foreground">
          {knownName ?? 'Type a name or email to find someone in this year’s lists.'}
        </p>
      </div>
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
      {isChecked && <FormError error={check.error ?? save.error} />}
      {isChecked && check.data && <EffectSummary effect={check.data} />}
      <div className="flex flex-wrap gap-2">
        <Button
          type="submit"
          variant={isChecked && check.data ? 'outline' : 'default'}
          disabled={check.isPending || save.isPending}
        >
          {check.isPending ? 'Checking…' : 'See what changes'}
        </Button>
        {isChecked && check.data && (
          <Button type="button" disabled={save.isPending} onClick={() => save.mutate(undefined)}>
            {save.isPending ? 'Saving…' : 'Save'}
          </Button>
        )}
      </div>
    </form>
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
