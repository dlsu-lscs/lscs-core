import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { PlaceSelect } from '@/components/PlaceSelect';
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
import type { DirectoryMember, DirectoryOfficer } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { catalogOptions } from '@/lib/queries';
import { Email } from './Email';
import { placeOf } from './place';

const NO_PLACES = { divisions: [], committees: [] };

export function Officers({
  officers,
  vacancies,
  place: firstPlace,
  actions,
  correctEmail,
}: {
  officers: DirectoryOfficer[];
  vacancies: string[];
  /** The division or committee to start with, such as "committee SI". Empty for everyone. */
  place: string;
  /** The buttons in each row, for people who can change positions. */
  actions?: (officer: DirectoryOfficer) => ReactNode;
  correctEmail: (person: DirectoryMember) => ReactNode;
}) {
  const [search, setSearch] = useState('');
  const [position, setPosition] = useState('');
  const [place, setPlace] = useState(firstPlace);
  const catalog = useQuery(catalogOptions).data ?? NO_PLACES;

  if (officers.length === 0) return <p>There are no officers in this year yet.</p>;

  const [kind, code] = place.split(' ');
  const found = officers.filter(
    (o) =>
      matches(o, search) &&
      (!position || o.position === position) &&
      (!place || (kind === 'committee' ? o.committee : o.division) === code),
  );
  // Keeps the API's order, highest first.
  const positions = new Map(officers.map((o) => [o.position, o.position_name]));
  return (
    <>
      <div className="grid grid-cols-2 gap-4 @2xl/main:grid-cols-3">
        <div className="col-span-2 @2xl/main:col-span-1">
          <SearchBox value={search} onChange={setSearch} />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="filter-position">Position</Label>
          <Select
            id="filter-position"
            value={position}
            onChange={(event) => setPosition(event.target.value)}
          >
            <option value="">All</option>
            {[...positions].map(([key, name]) => (
              <option key={key} value={key}>
                {name}
              </option>
            ))}
          </Select>
        </div>
        <PlaceSelect
          label="Committee"
          everywhere="All"
          catalog={catalog}
          value={place}
          onChange={setPlace}
        />
      </div>
      <div className="flex flex-wrap gap-x-6 gap-y-2 text-sm">
        <p role="status" className="text-muted-foreground">
          Showing {found.length} of {officers.length} positions
        </p>
        {vacancies.length > 0 && (
          <details>
            <summary className="w-fit cursor-pointer text-gold-text">
              Positions with nobody: {vacancies.length}
            </summary>
            <ul className="mt-2 grid list-disc gap-1 pl-5">
              {vacancies.map((vacancy) => (
                <li key={vacancy}>{vacancy}</li>
              ))}
            </ul>
          </details>
        )}
      </div>
      {found.length > 0 && (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Name</TableHead>
              {/* On narrow screens these are under the name instead. */}
              <TableHead className={WIDE}>Position</TableHead>
              <TableHead className={WIDE}>Committee or division</TableHead>
              <TableHead className={WIDE}>Since</TableHead>
              {actions && <TableHead>Change</TableHead>}
            </TableRow>
          </TableHeader>
          <TableBody>
            {found.map((officer) => (
              <TableRow key={officer.appointment_id}>
                <TableCell className="break-words whitespace-normal">
                  <span className="font-medium">{officer.full_name}</span>
                  <span className="block @2xl/main:hidden">
                    {officer.position_name}, {placeOf(officer)}
                  </span>
                  <Email email={officer.email} correct={correctEmail(officer)} />
                </TableCell>
                <TableCell className={WIDE}>{officer.position_name}</TableCell>
                <TableCell className={WIDE}>
                  {placeOf(officer)}
                  {officer.area_name && (
                    <span className="block text-muted-foreground">{officer.area_name}</span>
                  )}
                </TableCell>
                <TableCell className={WIDE}>{formatDate(officer.starts_on)}</TableCell>
                {actions && <TableCell>{actions(officer)}</TableCell>}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </>
  );
}

const WIDE = 'hidden @2xl/main:table-cell';
