'use client';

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
import { request, type Officer } from '@/lib/api';
import { useAction } from '@/lib/queries';

export function RemoveDeputy({
  committee,
  committeeName,
  deputy,
}: {
  committee: string;
  committeeName: string;
  deputy: Officer;
}) {
  const [isOpen, setIsOpen] = useState(false);
  const remove = useAction(
    () => request('DELETE', `/deputies/${committee}/${deputy.person_id}`),
    () => setIsOpen(false),
  );
  return (
    <AlertDialog
      open={isOpen}
      onOpenChange={(open) => {
        setIsOpen(open);
        remove.reset();
      }}
    >
      <AlertDialogTrigger asChild>
        <Button variant="outline" size="sm">
          Remove<span className="sr-only"> {deputy.full_name}</span>
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogTitle>Remove {deputy.full_name} as deputy?</AlertDialogTitle>
        <AlertDialogDescription>
          They lose any access that comes with being a deputy of {committeeName}, and keep their
          other position. You can add them again later.
        </AlertDialogDescription>
        <FormError error={remove.error} />
        <AlertDialogFooter>
          <AlertDialogCancel asChild>
            <Button variant="outline">Cancel</Button>
          </AlertDialogCancel>
          <Button
            variant="destructive"
            disabled={remove.isPending}
            onClick={() => remove.mutate(undefined)}
          >
            {remove.isPending ? 'Removing…' : 'Remove deputy'}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
