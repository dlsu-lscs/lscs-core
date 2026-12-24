'use client';

import { useQuery } from '@tanstack/react-query';
import Link from 'next/link';
import { FiPlus } from 'react-icons/fi';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { canCreateApiKeys, canSeeApiKeys } from '@/lib/access';
import type { ApiKey } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { apiKeysOptions, meOptions } from '@/lib/queries';
import { RevokeKey } from './RevokeKey';

export function ApiKeys() {
  return (
    <Load query={useQuery(meOptions)} what="your account">
      {(me) => (
        <>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <PageTitle>API keys</PageTitle>
            {canCreateApiKeys(me) && (
              <Button asChild>
                <Link href="/request-key">
                  <FiPlus aria-hidden />
                  New API key
                </Link>
              </Button>
            )}
          </div>
          {canSeeApiKeys(me) ? (
            <KeyList />
          ) : (
            <p role="alert">Only Research and Development members can use API keys.</p>
          )}
        </>
      )}
    </Load>
  );
}

function KeyList() {
  return (
    <Load query={useQuery(apiKeysOptions)} what="your API keys">
      {(keys) =>
        keys.length > 0 ? (
          <ul className="divide-y rounded-lg border bg-card">
            {keys.map((key) => (
              <KeyRow key={key.api_key_id} apiKey={key} />
            ))}
          </ul>
        ) : (
          <p className="text-muted-foreground">You have no API keys.</p>
        )
      }
    </Load>
  );
}

function KeyRow({ apiKey }: { apiKey: ApiKey }) {
  const { api_key_id, project, allowed_origin, is_admin, is_dev, created_at, expires_at } = apiKey;
  return (
    <li className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
      <div className="grid min-w-0 gap-1">
        <p className="flex flex-wrap items-center gap-2 font-medium">
          <span className="min-w-0 break-words">{project || 'Unnamed project'}</span>
          <Badge variant="outline">
            {is_admin ? 'Admin' : is_dev ? 'Development' : 'Production'}
          </Badge>
        </p>
        {allowed_origin && <p className="text-sm break-all">{allowed_origin}</p>}
        <p className="text-sm text-muted-foreground">
          Key {api_key_id} · Created {formatDate(created_at)} ·{' '}
          {expires_at ? `Expires ${formatDate(expires_at)}` : 'Never expires'}
        </p>
      </div>
      <RevokeKey apiKey={apiKey} />
    </li>
  );
}
