import { FiEdit2 } from 'react-icons/fi';
import { Field, Form } from '@/components/Form';
import { Panel } from '@/components/Panel';
import { Button } from '@/components/ui/button';
import { request, type DirectoryMember } from '@/lib/api';

export function CorrectEmail({ person }: { person: DirectoryMember }) {
  return (
    <Panel
      button={
        <Button variant="ghost" size="icon-xs" title="Correct email">
          <FiEdit2 aria-hidden />
          <span className="sr-only">Correct {person.full_name}’s email</span>
        </Button>
      }
      title={`Correct ${person.full_name}’s email`}
      description="They keep their positions and access, and sign in with the new email. If they’re signed in now, they’ll be signed out."
    >
      {(close) => (
        <Form
          submit="Save email"
          onSubmit={(email) => request('PUT', `/people/${person.person_id}/email`, email)}
          onDone={close}
        >
          <Field
            label="DLSU email"
            name="email"
            type="email"
            required
            defaultValue={person.email}
            hint="Correct it in your CSV too, or the next import will add the old email as a new person."
          />
        </Form>
      )}
    </Panel>
  );
}
