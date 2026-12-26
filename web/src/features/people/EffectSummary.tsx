import type { Effect } from '@/lib/api';

/** What a change does to people's access, before it's saved. */
export function EffectSummary({ effect: { gained, lost, warnings } }: { effect: Effect }) {
  const list = (roles: Effect['gained']) =>
    roles.map(({ full_name, app, role }) => `${full_name}: ${role} in ${app}`);
  return (
    <div role="status" className="grid gap-3 rounded-lg border bg-card p-4 text-sm">
      {gained.length + lost.length === 0 && <p>Nobody’s role in a tool changes.</p>}
      <Items title="Gets access" items={list(gained)} />
      <Items title="Loses access" items={list(lost)} />
      <Items title="Worth checking" items={warnings} />
    </div>
  );
}

function Items({ title, items }: { title: string; items: string[] }) {
  if (items.length === 0) return null;
  return (
    <div className="grid gap-1">
      <p className="font-medium">{title}</p>
      <ul className="grid list-disc gap-1 pl-5">
        {items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </div>
  );
}
