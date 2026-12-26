'use client';

import { useMutation } from '@tanstack/react-query';
import { useState } from 'react';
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
import { request, type DirectoryOfficer, type Effect } from '@/lib/api';
import { useAction } from '@/lib/queries';
import { EffectSummary } from './EffectSummary';
import { placeOf } from './place';

export function EndPosition({ officer }: { officer: DirectoryOfficer }) {
  const [isOpen, setIsOpen] = useState(false);
  const path = `/positions/${officer.appointment_id}`;
  const check = useMutation({
    mutationFn: () => request<Effect>('DELETE', `${path}?preview=true`),
  });
  const end = useAction(
    () => request<Effect>('DELETE', path),
    () => setIsOpen(false),
  );
  return (
    <AlertDialog
      open={isOpen}
      onOpenChange={(open) => {
        setIsOpen(open);
        end.reset();
        if (open) check.mutate();
      }}
    >
      <AlertDialogTrigger asChild>
        <Button variant="outline" size="sm">
          End<span className="sr-only"> {officer.full_name}’s position</span>
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogTitle>End {officer.full_name}’s position today?</AlertDialogTitle>
        <AlertDialogDescription>
          {officer.position_name}, {placeOf(officer)}. Remove them from the officer CSV too, or the
          next import will bring them back.
        </AlertDialogDescription>
        {check.isPending && <p role="status">Checking what changes…</p>}
        {check.data && <EffectSummary effect={check.data} />}
        <FormError error={end.error ?? check.error} />
        <AlertDialogFooter>
          <AlertDialogCancel asChild>
            <Button variant="outline">Cancel</Button>
          </AlertDialogCancel>
          <Button
            variant="destructive"
            disabled={!check.data || end.isPending}
            onClick={() => end.mutate(undefined)}
          >
            {end.isPending ? 'Ending…' : 'End position'}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
