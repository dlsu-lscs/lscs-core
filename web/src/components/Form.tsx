'use client';

import type { FormEvent, ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { messageFor } from '@/lib/api';
import { useAction } from '@/lib/queries';

export type Values = Record<string, string>;

export function FormError({ error }: { error: unknown }) {
  if (!error) return null;
  return (
    <p role="alert" className="text-sm font-medium text-destructive">
      {messageFor(error)}
    </p>
  );
}

/** A short form that sends its fields to the API, and shows a message if that fails. */
export function Form({
  children,
  submit,
  onSubmit,
}: {
  children: ReactNode;
  submit: string;
  onSubmit: (values: Values) => Promise<unknown>;
}) {
  const action = useAction(onSubmit);
  const send = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const entries = [...new FormData(event.currentTarget)];
    action.mutate(Object.fromEntries(entries.map(([key, value]) => [key, String(value)])));
  };
  return (
    <form onSubmit={send} className="grid max-w-2xl gap-4">
      {children}
      <FormError error={action.error} />
      <div>
        <Button type="submit" disabled={action.isPending}>
          {action.isPending ? 'Saving…' : submit}
        </Button>
      </div>
      {action.isSuccess && (
        <p role="status" className="text-sm text-muted-foreground">
          Saved.
        </p>
      )}
    </form>
  );
}
