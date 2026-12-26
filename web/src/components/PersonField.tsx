import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

/** Finds someone by name or email. The value is their email. */
export function PersonField({
  people,
  value,
  onChange,
}: {
  people: { email: string; full_name: string }[];
  value: string;
  onChange: (value: string) => void;
}) {
  const names = new Map(people.map((person) => [person.email, person.full_name]));
  return (
    <div className="grid gap-1.5">
      <Label htmlFor="person">DLSU email</Label>
      <Input
        id="person"
        type="email"
        list="people"
        required
        autoComplete="off"
        aria-describedby="person-name"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
      <datalist id="people">
        {[...names].map(([email, name]) => (
          <option key={email} value={email}>
            {name}
          </option>
        ))}
      </datalist>
      <p id="person-name" className="text-sm text-muted-foreground">
        {names.get(cleanEmail(value)) ??
          'Type a name or email to find someone in this year’s lists.'}
      </p>
    </div>
  );
}

export const cleanEmail = (email: string) => email.trim().toLowerCase();
