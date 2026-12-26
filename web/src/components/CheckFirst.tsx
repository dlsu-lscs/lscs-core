'use client';

import { useMutation } from '@tanstack/react-query';
import { useState, type FormEvent, type ReactNode } from 'react';
import { EffectSummary } from '@/components/EffectSummary';
import { FormError } from '@/components/Form';
import { Button } from '@/components/ui/button';
import { request, type Effect } from '@/lib/api';
import { useAction } from '@/lib/queries';

/** A form that shows who gains or loses access before it can be saved. */
export function CheckFirst({
  path,
  change,
  onDone,
  children,
}: {
  path: string;
  /** What the fields say now. */
  change: object;
  onDone: () => void;
  children: ReactNode;
}) {
  // What was last checked. Any difference means it has to be checked again.
  const key = JSON.stringify(change);
  const [checked, setChecked] = useState('');
  const check = useMutation({
    mutationFn: () => request<Effect>('POST', `${path}?preview=true`, change),
  });
  const save = useAction(() => request<Effect>('POST', path, change), onDone);
  const isChecked = checked === key;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    setChecked(key);
    save.reset();
    check.mutate();
  };
  return (
    <form onSubmit={submit} className="grid gap-4">
      {children}
      {isChecked && <FormError error={check.error ?? save.error} />}
      {isChecked && check.data && <EffectSummary effect={check.data} />}
      <div className="flex flex-wrap gap-2">
        <Button
          type="submit"
          variant={isChecked && check.data ? 'outline' : 'default'}
          disabled={check.isPending || save.isPending}
        >
          {check.isPending ? 'Checking…' : 'See what changes'}
        </Button>
        {isChecked && check.data && (
          <Button type="button" disabled={save.isPending} onClick={() => save.mutate(undefined)}>
            {save.isPending ? 'Saving…' : 'Save'}
          </Button>
        )}
      </div>
    </form>
  );
}
