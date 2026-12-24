'use client';

import { useRef, useState, type ChangeEvent } from 'react';
import { FiTrash2, FiUpload } from 'react-icons/fi';
import { MemberAvatar } from '@/components/MemberAvatar';
import { Button } from '@/components/ui/button';
import type { Member } from '@/lib/api';
import { validateImageSize } from '@/lib/image-utils';
import { useAction } from '@/lib/queries';
import { deletePhoto, uploadPhoto } from './upload';

export function ProfilePhoto({ me }: { me: Member }) {
  const picker = useRef<HTMLInputElement>(null);
  const [sizeError, setSizeError] = useState<string | null>(null);
  const upload = useAction(uploadPhoto);
  const remove = useAction(deletePhoto);
  const isBusy = upload.isPending || remove.isPending;

  const choose = (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    // Lets someone pick the same file again after an error.
    event.target.value = '';
    if (!file) return;
    const problem = validateImageSize(file);
    setSizeError(problem);
    upload.reset();
    remove.reset();
    if (!problem) upload.mutate(file);
  };

  const error =
    sizeError ??
    (upload.isError
      ? 'We couldn’t upload that photo. Please try again.'
      : remove.isError
        ? 'We couldn’t remove your photo. Please try again.'
        : null);
  return (
    <div className="flex flex-wrap items-center gap-4">
      <MemberAvatar member={me} className="size-20 [&_[data-slot=avatar-fallback]]:text-xl" />
      <div className="grid gap-2">
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={isBusy}
            onClick={() => picker.current?.click()}
          >
            <FiUpload aria-hidden />
            {upload.isPending ? 'Uploading…' : me.image_url ? 'Change photo' : 'Upload photo'}
          </Button>
          <input
            ref={picker}
            type="file"
            aria-label="Photo"
            accept="image/jpeg,image/png,image/webp"
            className="hidden"
            onChange={choose}
          />
          {me.image_url && (
            <Button
              variant="outline"
              size="sm"
              disabled={isBusy}
              onClick={() => {
                setSizeError(null);
                upload.reset();
                remove.mutate(undefined);
              }}
            >
              <FiTrash2 aria-hidden />
              {remove.isPending ? 'Removing…' : 'Remove photo'}
            </Button>
          )}
        </div>
        <p className="text-sm text-muted-foreground">JPG, PNG or WebP, up to 5 MB.</p>
        {error && (
          <p role="alert" className="text-sm font-medium text-destructive">
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
