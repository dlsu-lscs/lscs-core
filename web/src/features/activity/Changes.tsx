import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { formatDateTime } from '@/lib/format';
import { changesOptions, toolsOptions } from '@/lib/queries';
import { describeChange } from './describeChange';
import { Filter } from './Filter';
import { Pages } from './Pages';

export function Changes() {
  const [tool, setTool] = useState('');
  const tools = useQuery(toolsOptions).data ?? [];
  return (
    <>
      <Filter
        label="About"
        value={tool}
        onChange={setTool}
        options={[['', 'Everything'], ...tools.map(({ name }): [string, string] => [name, name])]}
      />
      <Pages
        query={useInfiniteQuery(changesOptions(tool))}
        what="the changes"
        empty="Nothing has been changed yet."
      >
        {(changes) => (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>When</TableHead>
                <TableHead>Who</TableHead>
                <TableHead>What they did</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {changes.map((change) => {
                const { what, detail } = describeChange(change);
                return (
                  <TableRow key={change.id}>
                    <TableCell>{formatDateTime(change.at)}</TableCell>
                    <TableCell className="font-medium">{change.actor_name}</TableCell>
                    <TableCell className="min-w-64 break-words whitespace-normal">
                      {what}
                      {detail && <span className="block text-muted-foreground">{detail}</span>}
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        )}
      </Pages>
    </>
  );
}
