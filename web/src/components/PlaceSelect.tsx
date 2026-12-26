import { useId } from 'react';
import { Label } from '@/components/ui/label';
import { Select } from '@/components/ui/select';
import type { Catalog } from '@/lib/api';

/** Chooses a division or one of its committees. The value is like "committee SI", or empty. */
export function PlaceSelect({
  label,
  everywhere,
  catalog: { divisions, committees },
  onlyDivisions = false,
  value,
  onChange,
}: {
  label: string;
  /** What an empty value is called. */
  everywhere: string;
  catalog: Pick<Catalog, 'divisions' | 'committees'>;
  onlyDivisions?: boolean;
  value: string;
  onChange: (value: string) => void;
}) {
  const id = useId();
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Select id={id} value={value} onChange={(event) => onChange(event.target.value)}>
        <option value="">{everywhere}</option>
        {divisions.map((division) => (
          <optgroup key={division.code} label={division.name}>
            <option value={`division ${division.code}`}>{division.name} division</option>
            {!onlyDivisions &&
              committees
                .filter(({ parent }) => parent === division.code)
                .map(({ code, name }) => (
                  <option key={code} value={`committee ${code}`}>
                    {name}
                  </option>
                ))}
          </optgroup>
        ))}
      </Select>
    </div>
  );
}
