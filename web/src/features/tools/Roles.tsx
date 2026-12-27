import { useQuery } from '@tanstack/react-query';
import { Confirm } from '@/components/Confirm';
import { Field, Form } from '@/components/Form';
import { Load } from '@/components/Load';
import { Panel } from '@/components/Panel';
import { Button } from '@/components/ui/button';
import { request, type Catalog, type Tool } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { catalogOptions, meOptions } from '@/lib/queries';
import { AddRule } from './AddRule';
import { describeRule } from './describeRule';
import { GiveRole } from './GiveRole';

export function Roles({ tool }: { tool: Tool }) {
  const catalog = useQuery(catalogOptions);
  return (
    <div className="grid gap-3">
      <p className="max-w-prose text-muted-foreground">
        Every answer already has the person’s position, so {tool.name} can decide what they can do
        by itself. Add roles only if you’d rather choose who gets them here.
      </p>
      <Load query={catalog} what="the roles">
        {(loaded) =>
          tool.roles.length === 0 ? (
            <p>No roles yet.</p>
          ) : (
            <ul className="grid items-start gap-4 @4xl/main:grid-cols-2">
              {tool.roles.map((role) => (
                <Role key={role.code} tool={tool} role={role} catalog={loaded} />
              ))}
            </ul>
          )
        }
      </Load>
      <div>
        <Panel
          button={<Button variant="outline">Add a role</Button>}
          title={`Add a role to ${tool.name}`}
          description="Nobody gets it until you choose who does."
        >
          {(close) => (
            <Form
              submit="Add role"
              onSubmit={(role) => request('POST', `/apps/${tool.id}/roles`, role)}
              onDone={close}
            >
              <Field
                label="Role"
                name="code"
                required
                maxLength={40}
                autoCapitalize="none"
                hint="Exactly what the tool checks for, such as admin. Use lowercase letters, numbers and _."
              />
              <Field label="What it’s for (optional)" name="description" />
            </Form>
          )}
        </Panel>
      </div>
    </div>
  );
}

function Role({
  tool,
  role,
  catalog,
}: {
  tool: Tool;
  role: Tool['roles'][number];
  catalog: Catalog;
}) {
  const me = useQuery(meOptions).data;
  const rules = tool.rules.filter((rule) => rule.role === role.code);
  const grants = tool.grants.filter((grant) => grant.role === role.code);
  return (
    <li className="grid gap-4 rounded-lg border bg-card p-4 shadow-xs">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <h3 className="font-mono font-semibold break-words">{role.code}</h3>
          <p className="text-sm break-words text-muted-foreground">{role.description}</p>
        </div>
        <Confirm
          button="Remove"
          about={`the ${role.code} role`}
          title={`Remove the ${role.code} role?`}
          confirm="Remove role"
          path={`/apps/${tool.id}/roles/${role.code}`}
        >
          Take it away from everyone below first.
        </Confirm>
      </div>
      {rules.length + grants.length === 0 && <p className="text-sm">Nobody gets this role yet.</p>}
      <ul className="grid gap-3 text-sm">
        {rules.map((rule) => {
          const who = describeRule(rule, catalog);
          return (
            <li key={rule.id} className="flex items-center justify-between gap-4">
              <span className="min-w-0 break-words">{who}</span>
              <Confirm
                button="Remove"
                about={`${role.code} from ${who}`}
                title={`Stop giving ${role.code} to this position?`}
                confirm="Remove rule"
                path={`/apps/${tool.id}/rules/${rule.id}`}
                preview
              >
                {who}
              </Confirm>
            </li>
          );
        })}
        {grants.map((grant) => (
          <li key={grant.id} className="flex items-center justify-between gap-4">
            <span className="min-w-0 break-words">
              {grant.full_name}, until {formatDate(grant.ends_on)}
              <span className="block text-muted-foreground">{grant.reason}</span>
            </span>
            {/* Nobody changes their own roles. */}
            {grant.person_id !== me?.id && (
              <Confirm
                button="Take back"
                about={`${role.code} from ${grant.full_name}`}
                title={`Take ${role.code} back from ${grant.full_name}?`}
                confirm="Take back role"
                path={`/apps/${tool.id}/grants/${grant.id}`}
              >
                They keep it if their position gives it to them too.
              </Confirm>
            )}
          </li>
        ))}
      </ul>
      <div className="flex flex-wrap gap-2">
        <AddRule tool={tool} role={role.code} catalog={catalog} />
        <GiveRole tool={tool} role={role.code} />
      </div>
    </li>
  );
}
