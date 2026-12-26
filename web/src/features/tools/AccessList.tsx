import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Load } from '@/components/Load';
import { matches, SearchBox } from '@/components/SearchBox';
import { Section } from '@/components/Section';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import type { Access, Tool } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { accessOptions } from '@/lib/queries';

export function AccessList({ tool }: { tool: Tool }) {
  return (
    <Section title="Who has a role today">
      <Load query={useQuery(accessOptions(tool.id))} what="who has a role">
        {(access) =>
          access.length > 0 ? <AccessTable access={access} /> : <p>Nobody has a role yet.</p>
        }
      </Load>
    </Section>
  );
}

function AccessTable({ access }: { access: Access[] }) {
  const [search, setSearch] = useState('');
  const found = access.filter((row) => matches(row, search));
  const count = (rows: Access[]) => new Set(rows.map((row) => row.person_id)).size;
  return (
    <>
      <div className="max-w-sm">
        <SearchBox value={search} onChange={setSearch} />
      </div>
      <p role="status" className="text-sm text-muted-foreground">
        Showing {count(found)} of {count(access)} people
      </p>
      {found.length > 0 && (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Name</TableHead>
              <TableHead>Role</TableHead>
              <TableHead>Why</TableHead>
              <TableHead>Until</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {/* Someone is listed once for each reason they have a role. */}
            {found.map((row) => (
              <TableRow key={[row.person_id, row.role, row.position, row.reason].join('|')}>
                <TableCell className="font-medium">
                  {row.full_name}
                  <span className="block font-normal text-muted-foreground">{row.email}</span>
                </TableCell>
                <TableCell>
                  <code>{row.role}</code>
                </TableCell>
                <TableCell className="min-w-48 whitespace-normal">
                  {row.position ?? `Given to them: ${row.reason}`}
                </TableCell>
                <TableCell>{formatDate(row.ends_on)}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </>
  );
}
