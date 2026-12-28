import { useState } from 'react';
import { Button } from '@/components/ui/button';

/** Text to copy into another app, such as settings or code. */
export function CopyBlock({
  label,
  text,
  button,
  isMain = false,
}: {
  /** What it is, for screen readers. */
  label: string;
  text: string;
  button: string;
  /** Makes the button stand out, when copying is the next thing to do. */
  isMain?: boolean;
}) {
  return (
    <div className="grid gap-2">
      <pre
        role="region"
        aria-label={label}
        tabIndex={0}
        className="overflow-x-auto rounded-md border bg-muted/50 p-3 text-sm outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
      >
        <code>{text}</code>
      </pre>
      <CopyButton text={text} isMain={isMain}>
        {button}
      </CopyButton>
    </div>
  );
}

export function CopyButton({
  text,
  children,
  isMain = false,
}: {
  text: string;
  children: string;
  isMain?: boolean;
}) {
  // Remembers what was copied, so the message goes away once the text changes.
  const [tried, setTried] = useState<{ text: string; worked: boolean }>();
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setTried({ text, worked: true });
    } catch {
      setTried({ text, worked: false });
    }
  };
  const result = tried?.text === text ? tried : undefined;
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button
        variant={isMain ? 'default' : 'outline'}
        size={isMain ? 'default' : 'sm'}
        onClick={() => void copy()}
      >
        {children}
      </Button>
      <p role="status" className="text-sm">
        {result && (result.worked ? 'Copied.' : 'Your browser didn’t let us copy it.')}
      </p>
    </div>
  );
}
