'use client';

import { useMutation } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { EffectSummary } from '@/components/EffectSummary';
import { FormError } from '@/components/Form';
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { request, type Effect } from '@/lib/api';
import { useAction } from '@/lib/queries';

/** A button that asks before it removes something. */
export function Confirm({
  button,
  variant = 'ghost',
  about,
  title,
  children,
  confirm,
  path,
  preview = false,
  onDone,
}: {
  button: string;
  /** Quiet by default, because it's usually in a list. */
  variant?: 'ghost' | 'outline';
  /** Finishes the button's name for screen readers, such as "Ana Lee’s position". */
  about: string;
  title: string;
  /** What happens, in a sentence or two. */
  children: ReactNode;
  /** The button that does it. */
  confirm: string;
  /** What to remove, as an API address. */
  path: string;
  /** Shows who gains or loses access first. */
  preview?: boolean;
  onDone?: () => void;
}) {
  const [isOpen, setIsOpen] = useState(false);
  const check = useMutation({
    mutationFn: () => request<Effect>('DELETE', `${path}?preview=true`),
  });
  const remove = useAction(
    () => request('DELETE', path),
    () => {
      setIsOpen(false);
      onDone?.();
    },
  );
  return (
    <AlertDialog
      open={isOpen}
      onOpenChange={(open) => {
        setIsOpen(open);
        remove.reset();
        if (open && preview) check.mutate();
      }}
    >
      <AlertDialogTrigger asChild>
        <Button variant={variant} size="sm">
          {button}
          <span className="sr-only"> {about}</span>
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogTitle>{title}</AlertDialogTitle>
        <AlertDialogDescription>{children}</AlertDialogDescription>
        {check.isPending && <p role="status">Checking what changes…</p>}
        {check.data && <EffectSummary effect={check.data} />}
        <FormError error={remove.error ?? check.error} />
        <AlertDialogFooter>
          <AlertDialogCancel asChild>
            <Button variant="outline">Cancel</Button>
          </AlertDialogCancel>
          <Button
            variant="destructive"
            disabled={(preview && !check.data) || remove.isPending}
            onClick={() => remove.mutate(undefined)}
          >
            {remove.isPending ? 'Working…' : confirm}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
