import { useEffect, useRef } from 'react';
import { CopyBlock } from '@/components/CopyBlock';
import { Button } from '@/components/ui/button';
import { settings, settingsNote } from './instructions';

/** A key that was just made. The API never sends it again. */
export interface NewKey {
  id: string;
  key: string;
}

/** The two lines that a tool's server needs. They have the key only right after it's made. */
export function AddSettings({
  newKey,
  hasKey,
  onSaved,
}: {
  newKey?: NewKey;
  /** Whether the tool has a key already, even if it can't be shown anymore. */
  hasKey: boolean;
  onSaved: () => void;
}) {
  return (
    <div className="grid gap-3">
      <p className="text-muted-foreground">
        Put these in the <code className="text-sm">.env</code> file where the tool’s server runs,
        then restart it. In Dokploy, use the app’s Environment tab and deploy it again.
      </p>
      {newKey ? (
        <NewSettings key={newKey.id} value={newKey.key} onSaved={onSaved} />
      ) : (
        <>
          <CopyBlock label="Settings without the key" text={settings()} button="Copy both lines" />
          <p className="text-sm text-muted-foreground">
            {hasKey
              ? 'A key is shown only when it’s made. If you lost it, make another one and revoke the old one.'
              : 'Once you make the key, it’s filled in here.'}
          </p>
        </>
      )}
      <p className="text-sm text-muted-foreground">{settingsNote}</p>
    </div>
  );
}

function NewSettings({ value, onSaved }: { value: string; onSaved: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  // On a phone it would start below the screen, and the key is shown only this once.
  useEffect(() => {
    box.current?.scrollIntoView({ block: 'nearest' });
  }, []);
  return (
    <div ref={box} className="grid gap-3 rounded-lg border border-brand bg-card p-4 shadow-xs">
      <p role="alert" className="font-medium">
        Copy these now. The key won’t be shown again.
      </p>
      <CopyBlock
        label="Settings with your new key"
        text={settings(value)}
        button="Copy both lines"
        isMain
      />
      <p className="text-sm text-muted-foreground">
        Keep the key out of GitHub, chats and the browser.
      </p>
      <div>
        <Button variant="outline" onClick={onSaved}>
          I’ve saved it
        </Button>
      </div>
    </div>
  );
}
