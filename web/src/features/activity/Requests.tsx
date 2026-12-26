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
import type { LoggedRequest } from '@/lib/api';
import { formatDateTime } from '@/lib/format';
import { requestsOptions, toolsOptions } from '@/lib/queries';
import { Filter } from './Filter';
import { Pages } from './Pages';

export function Requests() {
  const [source, setSource] = useState('');
  const [show, setShow] = useState('');
  const tools = useQuery(toolsOptions).data ?? [];
  return (
    <>
      <div className="flex flex-wrap gap-4">
        <Filter
          label="From"
          value={source}
          onChange={setSource}
          options={[
            ['', 'Everywhere'],
            ...tools.map(({ name }): [string, string] => [name, name]),
            ['Unknown key', 'Unknown key'],
            ['Sign-in', 'Sign-in'],
            ['Web', 'This web app'],
          ]}
        />
        <Filter
          label="Show"
          value={show}
          onChange={setShow}
          options={[
            ['', 'All requests'],
            ['problems', 'Refused, failed or not found'],
          ]}
        />
      </div>
      <Pages
        query={useInfiniteQuery(requestsOptions(source, show === 'problems'))}
        what="the requests"
        empty="No requests like this in the last 30 days."
      >
        {(requests) => (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>When</TableHead>
                <TableHead>From</TableHead>
                <TableHead>Request</TableHead>
                <TableHead>Answer</TableHead>
                <TableHead>Times</TableHead>
                <TableHead>Slowest</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {requests.map((line) => (
                <TableRow key={line.id}>
                  <TableCell>{formatDateTime(line.minute)}</TableCell>
                  <TableCell className="font-medium">{line.source}</TableCell>
                  <TableCell>
                    <code>{line.request}</code>
                  </TableCell>
                  <TableCell>
                    {answer(line)} <span className="text-muted-foreground">({line.status})</span>
                  </TableCell>
                  <TableCell>{line.times}</TableCell>
                  <TableCell>{line.slowest_ms} ms</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </Pages>
    </>
  );
}

function answer({ request, status, reason }: LoggedRequest) {
  if (reason) return reason;
  // A normal answer, not a mistake: the tool asked about someone who isn't in LSCS.
  if (status === 404 && request === 'POST /member') return 'Not an LSCS member';
  if (status === 404) return 'Not found';
  if (status >= 500) return 'Failed';
  return status >= 400 ? 'Refused' : 'Answered';
}
