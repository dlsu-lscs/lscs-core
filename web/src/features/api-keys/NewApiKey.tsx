'use client';

import { useQuery } from '@tanstack/react-query';
import Link from 'next/link';
import { useState } from 'react';
import { FiArrowLeft, FiCopy } from 'react-icons/fi';
import { Form, TextField, type Values } from '@/components/Form';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import { canCreateApiKeys } from '@/lib/access';
import { request, type NewApiKey as CreatedKey } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { meOptions } from '@/lib/queries';

export function NewApiKey() {
  const [created, setCreated] = useState<CreatedKey | null>(null);
  return (
    <Load query={useQuery(meOptions)} what="your account">
      {(me) => (
        <>
          <div className="grid justify-items-start gap-3">
            <Button variant="ghost" size="sm" className="-ml-2.5" asChild>
              <Link href="/api-keys">
                <FiArrowLeft aria-hidden />
                API keys
              </Link>
            </Button>
            <PageTitle>{created ? 'Copy your new key' : 'New API key'}</PageTitle>
          </div>
          {!canCreateApiKeys(me) ? (
            <p role="alert">
              Only Research and Development members who are AVP or higher can create API keys.
            </p>
          ) : created ? (
            <CreatedKeyPanel created={created} />
          ) : (
            <KeyForm onCreated={setCreated} />
          )}
        </>
      )}
    </Load>
  );
}

function KeyForm({ onCreated }: { onCreated: (key: CreatedKey) => void }) {
  const [isDev, setIsDev] = useState(false);
  const create = async ({ project, allowed_origin }: Values) =>
    onCreated(
      await request<CreatedKey>('POST', '/request-key', { project, allowed_origin, is_dev: isDev }),
    );
  return (
    <Form submit="Create key" onSubmit={create}>
      <TextField label="Project name" name="project" hint="Optional." maxLength={255} />
      <fieldset className="grid gap-2">
        <legend className="mb-2 text-sm font-medium">Used for</legend>
        {[
          { label: 'Production', dev: false },
          { label: 'Development', dev: true },
        ].map(({ label, dev }) => (
          <label key={label} className="flex items-center gap-2">
            <input
              type="radio"
              name="type"
              checked={isDev === dev}
              onChange={() => setIsDev(dev)}
              className="size-4 accent-primary"
            />
            {label}
          </label>
        ))}
      </fieldset>
      <TextField
        // Starts empty again when the type changes, since each type needs a different address.
        key={String(isDev)}
        label="App address"
        name="allowed_origin"
        type="url"
        required
        placeholder={isDev ? 'http://localhost:3000' : 'https://example.com'}
        hint={
          isDev
            ? 'Must start with http://localhost.'
            : 'Where the app is hosted. Each address can only have one key.'
        }
      />
    </Form>
  );
}

function CreatedKeyPanel({ created }: { created: CreatedKey }) {
  const [copy, setCopy] = useState<'idle' | 'copied' | 'failed'>('idle');
  const copyKey = () =>
    navigator.clipboard.writeText(created.api_key).then(
      () => setCopy('copied'),
      () => setCopy('failed'),
    );
  return (
    <div className="grid max-w-2xl gap-4">
      <p
        role="status"
        className="rounded-lg border border-brand/40 bg-brand/10 px-4 py-3 text-sm text-gold-text"
      >
        Save this key somewhere safe now. You won’t be able to see it again.
      </p>
      <code className="rounded-lg border bg-muted p-4 font-mono text-sm break-all">
        {created.api_key}
      </code>
      <div className="flex flex-wrap items-center gap-3">
        <Button onClick={() => void copyKey()}>
          <FiCopy aria-hidden />
          Copy key
        </Button>
        <p role="status" className="text-sm text-muted-foreground">
          {copy === 'copied' && 'Copied.'}
          {copy === 'failed' && 'Copying didn’t work. Select the key and copy it yourself.'}
        </p>
      </div>
      {created.expires_at && (
        <p className="text-sm text-muted-foreground">Expires {formatDate(created.expires_at)}.</p>
      )}
    </div>
  );
}
