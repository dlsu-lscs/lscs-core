import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Field, Form } from '@/components/Form';
import { Load } from '@/components/Load';
import { Panel } from '@/components/Panel';
import { cleanEmail, PersonField } from '@/components/PersonField';
import { Button } from '@/components/ui/button';
import { ApiError, request, type Directory, type Tool } from '@/lib/api';
import { directoryOptions } from '@/lib/queries';

/** Gives a role to one person, for exceptions. */
export function GiveRole({ tool, role }: { tool: Tool; role: string }) {
  return (
    <Panel
      button={
        <Button variant="outline" size="sm">
          Give to one person<span className="sr-only"> the {role} role</span>
        </Button>
      }
      title={`Give someone ${role}`}
      description="For exceptions. It ends with the officer year, or earlier if you choose a date."
    >
      {(close) => <LoadPeople tool={tool} role={role} onDone={close} />}
    </Panel>
  );
}

interface Props {
  tool: Tool;
  role: string;
  onDone: () => void;
}

function LoadPeople(props: Props) {
  return (
    <Load query={useQuery(directoryOptions())} what="the officers and members">
      {(directory) => <GrantForm directory={directory} {...props} />}
    </Load>
  );
}

function GrantForm({
  tool,
  role,
  directory: { officers, members },
  onDone,
}: Props & { directory: Directory }) {
  const [email, setEmail] = useState('');
  const people = [...members, ...officers];
  return (
    <Form
      submit="Give role"
      onSubmit={async ({ reason, ends_on }) => {
        const person = people.find((one) => one.email === cleanEmail(email));
        if (!person) {
          throw new ApiError(422, { error: 'Nobody in this year’s lists has that email.' });
        }
        return request('POST', `/apps/${tool.id}/grants`, {
          role,
          person_id: person.person_id,
          reason,
          ends_on: ends_on || undefined,
        });
      }}
      onDone={onDone}
    >
      <PersonField people={people} value={email} onChange={setEmail} />
      <Field label="Why they need it" name="reason" required maxLength={300} />
      <Field
        label="Last day (optional)"
        name="ends_on"
        type="date"
        hint="Leave it empty for the end of the officer year."
      />
    </Form>
  );
}
