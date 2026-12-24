/** A list of facts. Empty ones say so, instead of disappearing. */
export function Details({ items }: { items: [label: string, value: string | null | undefined][] }) {
  return (
    <dl className="grid gap-4 @lg/main:grid-cols-2">
      {items.map(([label, value]) => (
        <div key={label} className="min-w-0">
          <dt className="text-sm text-muted-foreground">{label}</dt>
          <dd className="break-words">{value || 'Not set'}</dd>
        </div>
      ))}
    </dl>
  );
}
