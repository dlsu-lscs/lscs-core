import { matches, SearchBox } from '@/components/SearchBox';
import { useState } from 'react';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import type { DirectoryMember } from '@/lib/api';

export function Members({ members }: { members: DirectoryMember[] }) {
  const [search, setSearch] = useState('');
  if (members.length === 0) return <p>This year’s member list hasn’t been imported yet.</p>;

  const found = members.filter((member) => matches(member, search));
  return (
    <>
      <div className="max-w-sm">
        <SearchBox value={search} onChange={setSearch} />
      </div>
      <p role="status" className="text-sm text-muted-foreground">
        Showing {found.length} of {members.length} members
      </p>
      {found.length > 0 && (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Name</TableHead>
              <TableHead>Email</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {found.map((member) => (
              <TableRow key={member.person_id}>
                <TableCell className="font-medium">{member.full_name}</TableCell>
                <TableCell>{member.email}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </>
  );
}
