import { useState } from 'react';
import { CheckFirst } from '@/components/CheckFirst';
import { Panel } from '@/components/Panel';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import type { Catalog, Tool } from '@/lib/api';

/** Gives a role to everyone in a position. */
export function AddRule({ tool, role, catalog }: { tool: Tool; role: string; catalog: Catalog }) {
  return (
    <Panel
      button={
        <Button variant="outline" size="sm">
          Give to a position<span className="sr-only"> the {role} role</span>
        </Button>
      }
      title={`Who gets ${role}?`}
      description="Whoever holds the position gets the role, this year and every year after."
    >
      {(close) => <RuleForm tool={tool} role={role} catalog={catalog} onDone={close} />}
    </Panel>
  );
}

function RuleForm({
  tool,
  role,
  catalog,
  onDone,
}: {
  tool: Tool;
  role: string;
  catalog: Catalog;
  onDone: () => void;
}) {
  const [position, setPosition] = useState('');
  // Such as "committee SI". A position can be limited to a division or a committee, not both.
  const [place, setPlace] = useState('');
  const belongsTo = catalog.positions.find(({ code }) => code === position)?.belongs_to;
  const [kind, code] = place.split(' ');
  return (
    <CheckFirst
      path={`/apps/${tool.id}/rules`}
      change={{
        role,
        position: position === 'any' ? undefined : position,
        division: kind === 'division' ? code : undefined,
        committee: kind === 'committee' ? code : undefined,
      }}
      onDone={onDone}
    >
      <div className="grid gap-1.5">
        <Label htmlFor="rule-position">Position</Label>
        <Select
          id="rule-position"
          required
          value={position}
          onChange={(event) => {
            setPosition(event.target.value);
            setPlace('');
          }}
        >
          <option value="" disabled>
            Choose one
          </option>
          {catalog.positions.map(({ code, name }) => (
            <option key={code} value={code}>
              {name}
            </option>
          ))}
          <option value="any">Every officer</option>
        </Select>
      </div>
      {position && belongsTo !== 'society' && (
        <div className="grid gap-1.5">
          <Label htmlFor="rule-place">Where</Label>
          <Select id="rule-place" value={place} onChange={(event) => setPlace(event.target.value)}>
            <option value="">Everywhere</option>
            <optgroup label="Divisions">
              {catalog.divisions.map(({ code, name }) => (
                <option key={code} value={`division ${code}`}>
                  {name} division
                </option>
              ))}
            </optgroup>
            {belongsTo !== 'division' && (
              <optgroup label="Committees">
                {catalog.committees.map(({ code, name }) => (
                  <option key={code} value={`committee ${code}`}>
                    {name}
                  </option>
                ))}
              </optgroup>
            )}
          </Select>
        </div>
      )}
    </CheckFirst>
  );
}
