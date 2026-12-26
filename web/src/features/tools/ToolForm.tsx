import { Field, Form } from '@/components/Form';
import { request, type Tool } from '@/lib/api';

/** Adds a tool, or changes the one it's given. */
export function ToolForm({ tool, onDone }: { tool?: Tool; onDone: (id: string) => void }) {
  return (
    <Form
      submit={tool ? 'Save' : 'Add tool'}
      onSubmit={async ({ name, can_check_members }) => {
        const settings = { name, can_check_members: can_check_members === 'on' };
        if (!tool) return request<{ id: string }>('POST', '/apps', settings);
        await request('PUT', `/apps/${tool.id}`, settings);
        return tool;
      }}
      onDone={({ id }) => onDone(id)}
    >
      <Field label="Name" name="name" required maxLength={60} defaultValue={tool?.name} />
      <label className="flex items-start gap-2 text-sm">
        <input
          type="checkbox"
          name="can_check_members"
          className="mt-0.5 size-4 accent-primary"
          defaultChecked={tool?.can_check_members}
        />
        <span>
          It can look up regular members
          <span className="block text-muted-foreground">
            Without this, it finds only officers and people with a role in it.
          </span>
        </span>
      </label>
    </Form>
  );
}
