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
import { request, type ApiKey } from '@/lib/api';
import { useAction } from '@/lib/queries';

export function RevokeKey({ apiKey }: { apiKey: ApiKey }) {
  const [isOpen, setIsOpen] = useState(false);
  const revoke = useAction(
    () => request('DELETE', `/api-keys/${apiKey.api_key_id}`),
    () => setIsOpen(false),
  );
  const name = apiKey.project || 'Unnamed project';
  return (
    <AlertDialog
      open={isOpen}
      onOpenChange={(open) => {
        setIsOpen(open);
        revoke.reset();
      }}
    >
      <AlertDialogTrigger asChild>
        <Button variant="outline" size="sm">
          Revoke<span className="sr-only"> {name}</span>
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogTitle>Revoke this API key?</AlertDialogTitle>
        <AlertDialogDescription>
          This removes the key for “{name}”. You can’t undo it.
        </AlertDialogDescription>
        <FormError error={revoke.error} />
        <AlertDialogFooter>
          <AlertDialogCancel asChild>
            <Button variant="outline">Cancel</Button>
          </AlertDialogCancel>
          <Button
            variant="destructive"
            disabled={revoke.isPending}
            onClick={() => revoke.mutate(undefined)}
          >
            {revoke.isPending ? 'Revoking…' : 'Revoke key'}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
