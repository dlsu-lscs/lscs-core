'use client';

import { useId, type ComponentProps, type FormEvent, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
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

export function Field({
  label,
  hint,
  ...input
}: ComponentProps<'input'> & { label: string; hint?: string }) {
  const id = useId();
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Input id={id} aria-describedby={hint && `${id}-hint`} autoComplete="off" {...input} />
      {hint && (
        <p id={`${id}-hint`} className="text-sm text-muted-foreground">
          {hint}
        </p>
      )}
    </div>
  );
}

/** A short form that sends its fields to the API, and shows a message if that fails. */
export function Form<R>({
  children,
  submit,
  onSubmit,
  onDone,
  inline = false,
}: {
  children: ReactNode;
  submit: string;
  onSubmit: (values: Values) => Promise<R>;
  onDone?: (result: R) => void;
  /** Puts a quieter button next to the field, for a form that's on the page many times. */
  inline?: boolean;
}) {
  const action = useAction(onSubmit, onDone);
  const send = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const entries = [...new FormData(event.currentTarget)];
    action.mutate(Object.fromEntries(entries.map(([key, value]) => [key, String(value)])));
  };
  return (
    <form
      onSubmit={send}
      className={inline ? 'flex flex-wrap items-end gap-3' : 'grid max-w-2xl gap-4'}
    >
      {children}
      <FormError error={action.error} />
      <div>
        <Button type="submit" variant={inline ? 'outline' : 'default'} disabled={action.isPending}>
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
