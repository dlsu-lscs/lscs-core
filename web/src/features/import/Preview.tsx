import { FormError } from '@/components/Form';
import { Section } from '@/components/Section';
import { Button } from '@/components/ui/button';
import type { ImportResult } from '@/lib/api';

export function Preview({
  result,
  year,
  isSaving,
  error,
  onSave,
}: {
  result: ImportResult;
  year: string;
  isSaving: boolean;
  error: unknown;
  onSave: () => void;
}) {
  const { saved, problems, warnings, changes, new_members, already_members } = result;
  if (problems.length > 0) {
    return (
      <Section title="Fix these in the file first">
        <p>Nothing was saved. Fix the file, then choose it again.</p>
        <Items items={problems} />
      </Section>
    );
  }

  const count = changes.length + new_members;
  if (count === 0) {
    return (
      <p role="status">
        {year} already has everything in this file, so there’s nothing to{' '}
        {saved ? 'change' : 'save'}.
      </p>
    );
  }
  const kinds = [...new Set(changes.map((change) => change.what))];
  return (
    <Section title={saved ? `Saved to ${year}` : `What would change in ${year}`}>
      {saved && <p role="status">Everything below is saved.</p>}
      {new_members > 0 && (
        <p>
          {new_members} new {new_members === 1 ? 'member' : 'members'}. {already_members} in the
          file {already_members === 1 ? 'was' : 'were'} already added.
        </p>
      )}
      {kinds.map((kind) => {
        const items = changes.filter((change) => change.what === kind);
        return (
          <details key={kind} className="rounded-lg border bg-card p-4 shadow-xs">
            <summary className="cursor-pointer font-medium">
              {kind}: {items.length}
            </summary>
            <Items items={items.map((change) => change.detail)} />
          </details>
        );
      })}
      {warnings.length > 0 && (
        <div className="grid gap-2">
          <h3 className="font-medium">Worth checking</h3>
          <Items items={warnings} />
        </div>
      )}
      {!saved && (
        <>
          <FormError error={error} />
          <div>
            <Button onClick={onSave} disabled={isSaving}>
              {isSaving ? 'Saving…' : 'Save these changes'}
            </Button>
          </div>
        </>
      )}
    </Section>
  );
}

function Items({ items }: { items: string[] }) {
  return (
    <ul className="mt-2 grid max-h-96 list-disc gap-1 overflow-y-auto pl-5 text-sm break-words">
      {items.map((item) => (
        <li key={item}>{item}</li>
      ))}
    </ul>
  );
}
