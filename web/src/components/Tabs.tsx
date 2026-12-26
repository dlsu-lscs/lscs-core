import { Button } from '@/components/ui/button';

/** Switches between lists on one page. */
export function Tabs<T extends string>({
  label,
  tabs,
  value,
  onChange,
}: {
  label: string;
  tabs: readonly (readonly [key: T, label: string])[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div role="group" aria-label={label} className="flex flex-wrap gap-2">
      {tabs.map(([key, name]) => (
        <Button
          key={key}
          variant="outline"
          aria-pressed={value === key}
          className="aria-pressed:border-brand aria-pressed:text-gold-text dark:aria-pressed:border-brand"
          onClick={() => onChange(key)}
        >
          {name}
        </Button>
      ))}
    </div>
  );
}
