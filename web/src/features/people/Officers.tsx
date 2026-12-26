import { useState, type ReactNode } from 'react';
import { matches, SearchBox } from '@/components/SearchBox';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import type { DirectoryOfficer } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { placeOf } from './place';

export function Officers({
  officers,
  vacancies,
  actions,
}: {
  officers: DirectoryOfficer[];
  vacancies: string[];
  /** The buttons in each row, for people who can change positions. */
  actions?: (officer: DirectoryOfficer) => ReactNode;
}) {
  const [search, setSearch] = useState('');
  const [position, setPosition] = useState('');
  const [division, setDivision] = useState('');
  const [committee, setCommittee] = useState('');

  if (officers.length === 0) return <p>There are no officers in this year yet.</p>;

  const inDivision = officers.filter((o) => !division || o.division_name === division);
  const found = inDivision.filter(
    (o) =>
      matches(o, search) &&
      (!position || o.position_name === position) &&
      (!committee || o.committee_name === committee),
  );
  return (
    <>
      {vacancies.length > 0 && (
        <details className="max-w-3xl rounded-lg border bg-card p-4 shadow-xs">
          <summary className="cursor-pointer font-medium">
            Positions with nobody: {vacancies.length}
          </summary>
          <ul className="mt-2 grid list-disc gap-1 pl-5 text-sm">
            {vacancies.map((vacancy) => (
              <li key={vacancy}>{vacancy}</li>
            ))}
          </ul>
        </details>
      )}
      <div className="grid gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4">
        <SearchBox value={search} onChange={setSearch} />
        {/* Positions keep the API's order, highest first. */}
        <Choice
          label="Position"
          value={position}
          options={officers.map((o) => o.position_name)}
          onChange={setPosition}
        />
        <Choice
          label="Division"
          value={division}
          options={officers.map((o) => o.division_name).sort()}
          onChange={(value) => {
            setDivision(value);
            setCommittee('');
          }}
        />
        <Choice
          label="Committee"
          value={committee}
          options={inDivision.map((o) => o.committee_name).sort()}
          onChange={setCommittee}
        />
      </div>
      <p role="status" className="text-sm text-muted-foreground">
        Showing {found.length} of {officers.length} positions
      </p>
      {found.length > 0 && (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Name</TableHead>
              <TableHead>Position</TableHead>
              <TableHead>Committee or division</TableHead>
              <TableHead>Email</TableHead>
              <TableHead>Since</TableHead>
              {actions && <TableHead>Change</TableHead>}
            </TableRow>
          </TableHeader>
          <TableBody>
            {found.map((officer) => (
              <TableRow key={officer.appointment_id}>
                <TableCell className="font-medium">{officer.full_name}</TableCell>
                <TableCell>{officer.position_name}</TableCell>
                <TableCell>
                  {placeOf(officer)}
                  {officer.area_name && (
                    <span className="block text-muted-foreground">{officer.area_name}</span>
                  )}
                </TableCell>
                <TableCell>{officer.email}</TableCell>
                <TableCell>{formatDate(officer.starts_on)}</TableCell>
                {actions && <TableCell>{actions(officer)}</TableCell>}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </>
  );
}

/** A filter with every different value in the list. */
function Choice({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: (string | null)[];
  onChange: (value: string) => void;
}) {
  const id = `filter-${label.toLowerCase()}`;
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Select id={id} value={value} onChange={(event) => onChange(event.target.value)}>
        <option value="">All</option>
        {[...new Set(options)].map(
          (option) =>
            option && (
              <option key={option} value={option}>
                {option}
              </option>
            ),
        )}
      </Select>
    </div>
  );
}
