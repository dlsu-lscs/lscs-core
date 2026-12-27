import type { ReactNode } from 'react';

/** Someone's email, and a button to correct it for people who can. */
export function Email({ email, correct }: { email: string; correct: ReactNode }) {
  return (
    <span className="flex items-center gap-1 text-muted-foreground">
      <span className="min-w-0 break-words">{email}</span>
      {correct}
    </span>
  );
}
