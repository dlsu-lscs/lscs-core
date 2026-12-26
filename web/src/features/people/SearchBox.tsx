import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

export function SearchBox({
  value,
  onChange,
}: {
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor="search">Name or email</Label>
      <Input
        id="search"
        type="search"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </div>
  );
}

/** Ignores capital letters and accents, so "nina" finds "Niña". */
const simplify = (text: string) =>
  text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase();

export const matches = (person: { full_name: string; email: string }, search: string) =>
  simplify(`${person.full_name} ${person.email}`).includes(simplify(search.trim()));
