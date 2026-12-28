import { Confirm } from '@/components/Confirm';
import { Field, Form } from '@/components/Form';
import { Panel } from '@/components/Panel';
import { Button } from '@/components/ui/button';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { request, type Tool, type ToolKey } from '@/lib/api';
import { formatDate, formatDateTime } from '@/lib/format';
import type { NewKey } from './AddSettings';
import { workingKeys } from './connection';

/** The tool's keys, and the button that makes one. */
export function Keys({ tool, onNewKey }: { tool: Tool; onNewKey: (key: NewKey) => void }) {
  const working = workingKeys(tool);
  const revoked = tool.keys.filter((key) => key.revoked_at);
  return (
    <div className="grid gap-3">
      <p className="text-muted-foreground">
        A key proves that a request comes from {tool.name}. Make one for each place it runs, so you
        can revoke one without stopping the others.
      </p>
      {working.length > 0 && <KeyTable tool={tool} keys={working} />}
      <div>
        <Panel
          button={
            <Button variant={working.length > 0 ? 'outline' : 'default'}>
              {working.length > 0 ? 'Make another key' : 'Make a key'}
            </Button>
          }
          title={`Make a key for ${tool.name}`}
          description="Next, you’ll copy it into the tool’s settings."
        >
          {(close) => (
            <Form
              submit="Make key"
              onSubmit={({ name }) => request<NewKey>('POST', `/apps/${tool.id}/keys`, { name })}
              onDone={(key) => {
                onNewKey(key);
                close();
              }}
            >
              <Field
                label="Where it will run"
                name="name"
                required
                maxLength={60}
                hint="Such as dev or production"
              />
            </Form>
          )}
        </Panel>
      </div>
      {revoked.length > 0 && (
        <details>
          <summary className="w-fit cursor-pointer text-sm">Revoked keys: {revoked.length}</summary>
          <ul className="mt-2 grid gap-1 text-sm text-muted-foreground">
            {revoked.map((key) => (
              <li key={key.id}>
                {key.name} (…{key.ending}), revoked on {formatDate(key.revoked_at ?? '')}
              </li>
            ))}
          </ul>
        </details>
      )}
    </div>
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
