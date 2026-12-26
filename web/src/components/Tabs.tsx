import type { ReactNode } from 'react';

/** Switches between lists on one page. */
export function Tabs<T extends string>({
  label,
  tabs,
  value,
  onChange,
  action,
}: {
  label: string;
  tabs: readonly (readonly [key: T, label: string])[];
  value: T;
  onChange: (value: T) => void;
  /** A button for the list that's showing. */
  action?: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-3 border-b">
      <div role="group" aria-label={label} className="order-last flex gap-6 @lg/main:order-none">
        {tabs.map(([key, name]) => (
          <button
            key={key}
            type="button"
            aria-pressed={value === key}
            className="-mb-px h-10 rounded-t-sm border-b-2 border-transparent text-sm font-medium text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-pressed:border-brand aria-pressed:text-foreground"
            onClick={() => onChange(key)}
          >
            {name}
          </button>
        ))}
      </div>
      {action && <div className="@lg/main:pb-2">{action}</div>}
    </div>
  );
}
