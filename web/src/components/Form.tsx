'use client';

import { useId, type ComponentProps, type FormEvent, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ApiError, messageFor } from '@/lib/api';
import { useAction } from '@/lib/queries';

export type Values = Record<string, string>;

export function FormError({ error }: { error: unknown }) {
  if (!error) return null;
  const details = error instanceof ApiError ? error.details : [];
  return (
    <div role="alert" className="text-sm font-medium text-destructive">
      <p>{messageFor(error)}</p>
      {details.length > 0 && <p>{details.join('. ')}</p>}
    </div>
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

export function TextField({
  label,
  hint,
  ...props
}: { label: string; hint?: string } & ComponentProps<typeof Input>) {
  const id = useId();
  return (
    <div className="grid content-start gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Input id={id} aria-describedby={hint && `${id}-hint`} {...props} />
      {hint && (
        <p id={`${id}-hint`} className="text-sm text-muted-foreground">
          {hint}
        </p>
      )}
    </div>
  );
}
