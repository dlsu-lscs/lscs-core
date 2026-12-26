'use client';

import { useQuery } from '@tanstack/react-query';
import { useState, type FormEvent } from 'react';
import { FormError } from '@/components/Form';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import { request, type ImportResult, type YearChoice } from '@/lib/api';
import { importYearsOptions, useAction } from '@/lib/queries';
import { Preview } from './Preview';

export function ImportList() {
  return (
    <>
      <div className="grid gap-1">
        <PageTitle>Import a list</PageTitle>
        <p className="max-w-prose text-muted-foreground">
          Export the Officers or Members tab of the CSO organization database as a CSV. You’ll see
          what would change before anything is saved.
        </p>
      </div>
      <Load query={useQuery(importYearsOptions)} what="the officer years">
        {(years) => <ImportForm years={years} />}
      </Load>
    </>
  );
}

const ABOUT = {
  officers:
    'The file is the whole list. Anyone who isn’t in it loses their position today. Deputy VPs stay, because they’re set on the Deputies page.',
  members: 'This only adds people, so you can import late sign-ups on their own.',
};
type List = keyof typeof ABOUT;

function ImportForm({ years }: { years: YearChoice[] }) {
  const [list, setList] = useState<List>('officers');
  const [firstYear, setFirstYear] = useState(years[0].first_year);
  const [file, setFile] = useState<File>();

  const send = (confirm: boolean) =>
    request<ImportResult>(
      'POST',
      `/imports/${list}?first_year=${firstYear}&confirm=${confirm}`,
      file,
    );
  const check = useAction(() => send(false));
  const save = useAction(() => send(true));
  // A preview is only right for the choices it was made with.
  const startOver = () => {
    check.reset();
    save.reset();
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    startOver();
    check.mutate(undefined);
  };

  const year = years.find((y) => y.first_year === firstYear) ?? years[0];
  const result = save.data ?? check.data;
  return (
    <div className="grid max-w-3xl gap-6">
      <form onSubmit={submit} className="grid gap-4 rounded-lg border bg-card p-4 shadow-xs">
        <div className="grid gap-4 @lg/main:grid-cols-2">
          <div className="grid content-start gap-1.5">
            <Label htmlFor="list">List</Label>
            <Select
              id="list"
              value={list}
              onChange={(event) => {
                setList(event.target.value as List);
                startOver();
              }}
            >
              <option value="officers">Officers</option>
              <option value="members">Members</option>
            </Select>
          </div>
          <div className="grid content-start gap-1.5">
            <Label htmlFor="year">Officer year</Label>
            <Select
              id="year"
              value={firstYear}
              aria-describedby="year-now"
              onChange={(event) => {
                setFirstYear(Number(event.target.value));
                startOver();
              }}
            >
              {years.map(({ first_year, name }) => (
                <option key={first_year} value={first_year}>
                  {name}
                </option>
              ))}
            </Select>
            <p id="year-now" className="text-sm text-muted-foreground">
              Officers: {year.officers}. Members: {year.members}.
            </p>
          </div>
        </div>
        <p className="max-w-prose text-sm text-muted-foreground">{ABOUT[list]}</p>
        <div className="grid gap-1.5">
          <Label htmlFor="file">CSV file</Label>
          <Input
            id="file"
            type="file"
            className="file:mr-3"
            accept=".csv,text/csv"
            required
            onChange={(event) => {
              setFile(event.target.files?.[0]);
              startOver();
            }}
          />
        </div>
        <FormError error={check.error} />
        <div>
          <Button type="submit" variant={result ? 'outline' : 'default'} disabled={check.isPending}>
            {check.isPending ? 'Checking…' : 'Check the list'}
          </Button>
        </div>
      </form>
      {result && (
        <Preview
          result={result}
          year={year.name}
          isSaving={save.isPending}
          error={save.error}
          onSave={() => save.mutate(undefined)}
        />
      )}
    </div>
  );
}
