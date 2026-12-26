import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

/** A key that was just made. The API never sends it again. */
export function NewKey({ value, onDone }: { value: string; onDone: () => void }) {
  const [message, setMessage] = useState('');
  const copy = () =>
    navigator.clipboard.writeText(value).then(
      () => setMessage('Copied.'),
      () => setMessage('We couldn’t copy it. Select the key and copy it yourself.'),
    );
  return (
    <div className="grid max-w-2xl gap-3 rounded-lg border border-brand bg-card p-4 shadow-xs">
      <div className="grid gap-1.5">
        <Label htmlFor="new-key">Your new key</Label>
        <Input
          id="new-key"
          readOnly
          autoFocus
          aria-describedby="new-key-help"
          className="font-mono"
          value={value}
          onFocus={(event) => event.target.select()}
        />
        <p id="new-key-help" className="text-sm text-muted-foreground">
          Copy it into the tool’s server settings now, because it won’t be shown again. Keep it out
          of GitHub, chats and the browser.
        </p>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <Button onClick={() => void copy()}>Copy key</Button>
        <Button variant="outline" onClick={onDone}>
          I’ve saved it
        </Button>
        <p role="status" className="text-sm">
          {message}
        </p>
      </div>
    </div>
  );
}
