import { useState } from 'react';
import { Confirm } from '@/components/Confirm';
import { Field, Form } from '@/components/Form';
import { Panel } from '@/components/Panel';
import { Section } from '@/components/Section';
import { Button } from '@/components/ui/button';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { apiUrl, request, type Tool, type ToolKey } from '@/lib/api';
import { formatDate, formatDateTime } from '@/lib/format';
import { NewKey } from './NewKey';

export function Keys({ tool }: { tool: Tool }) {
  // Kept on the page, not in the panel, so closing the panel can't lose it.
  const [newKey, setNewKey] = useState<string>();
  const working = tool.keys.filter((key) => !key.revoked_at);
  const revoked = tool.keys.filter((key) => key.revoked_at);
  return (
    <Section title="Keys">
      <p className="max-w-prose text-muted-foreground">
        A key proves that a request comes from {tool.name}. Its server sends the key to{' '}
        <code className="break-words">{apiUrl()}</code>.
      </p>
      {newKey && <NewKey value={newKey} onDone={() => setNewKey(undefined)} />}
      {working.length > 0 ? <KeyTable tool={tool} keys={working} /> : <p>No working keys.</p>}
      <div>
        <Panel
          button={<Button variant={working.length > 0 ? 'outline' : 'default'}>Make a key</Button>}
          title={`Make a key for ${tool.name}`}
          description="Use a different key for each place it runs, so you can revoke one without stopping the others."
        >
          {(close) => (
            <Form
              submit="Make key"
              onSubmit={({ name }) =>
                request<{ key: string }>('POST', `/apps/${tool.id}/keys`, { name })
              }
              onDone={({ key }) => {
                setNewKey(key);
                close();
              }}
            >
              <Field
                label="Where it’s used"
                name="name"
                required
                maxLength={60}
                hint="Such as production or dev"
              />
            </Form>
          )}
        </Panel>
      </div>
      {revoked.length > 0 && (
        <details>
          <summary className="cursor-pointer text-sm">Revoked keys: {revoked.length}</summary>
          <ul className="mt-2 grid gap-1 text-sm text-muted-foreground">
            {revoked.map((key) => (
              <li key={key.id}>
                {key.name} (…{key.ending}), revoked on {formatDate(key.revoked_at ?? '')}
              </li>
            ))}
          </ul>
        </details>
      )}
    </Section>
  );
}

function KeyTable({ tool, keys }: { tool: Tool; keys: ToolKey[] }) {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Used in</TableHead>
          <TableHead>Ends in</TableHead>
          <TableHead>Made</TableHead>
          <TableHead>Last used</TableHead>
          <TableHead>Change</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {keys.map((key) => (
          <TableRow key={key.id}>
            <TableCell className="font-medium">{key.name}</TableCell>
            <TableCell>
              <code>…{key.ending}</code>
            </TableCell>
            <TableCell>{formatDate(key.created_at)}</TableCell>
            <TableCell>{key.last_used_at ? formatDateTime(key.last_used_at) : 'Never'}</TableCell>
            {/* Lines the button's words up with the heading. */}
            <TableCell className="-ml-3 block">
              <Confirm
                button="Revoke"
                about={`the ${key.name} key`}
                title={`Revoke the ${key.name} key?`}
                confirm="Revoke key"
                path={`/apps/${tool.id}/keys/${key.id}`}
              >
                It stops working right away and can’t be turned back on. Anywhere that still uses it
                can’t ask Core anything until it has a new key.
              </Confirm>
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
