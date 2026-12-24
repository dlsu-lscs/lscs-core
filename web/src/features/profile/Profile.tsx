'use client';

import { useQuery } from '@tanstack/react-query';
import { Details } from '@/components/Details';
import { Form, TextField } from '@/components/Form';
import { Load } from '@/components/Load';
import { PageTitle, Section } from '@/components/Section';
import { request } from '@/lib/api';
import { meOptions } from '@/lib/queries';
import { ProfilePhoto } from './ProfilePhoto';

export function Profile() {
  return (
    <Load query={useQuery(meOptions)} what="your profile">
      {(me) => (
        <>
          <PageTitle>{me.full_name}</PageTitle>
          <Section title="Photo">
            <ProfilePhoto me={me} />
          </Section>
          <Section title="LSCS record">
            <div className="max-w-2xl rounded-lg border bg-card p-4">
              <Details
                items={[
                  ['Email', me.email],
                  ['Position', me.position_name],
                  ['Committee', me.committee_name],
                  ['Division', me.division_name],
                  ['College', me.college],
                  ['Program', me.program],
                ]}
              />
            </div>
            <p className="text-sm text-muted-foreground">
              If something here is wrong, ask your head to correct it.
            </p>
          </Section>
          <Section title="Contact and interests">
            <Form submit="Save changes" onSubmit={(values) => request('PUT', '/auth/me', values)}>
              <div className="grid gap-4 @lg/main:grid-cols-2">
                <TextField
                  label="Nickname"
                  name="nickname"
                  defaultValue={me.nickname ?? ''}
                  maxLength={100}
                />
                <TextField
                  label="Contact number"
                  name="contact_number"
                  type="tel"
                  autoComplete="tel"
                  defaultValue={me.contact_number ?? ''}
                  maxLength={32}
                />
                <TextField
                  label="Telegram"
                  name="telegram"
                  placeholder="@username"
                  defaultValue={me.telegram ?? ''}
                  maxLength={100}
                />
                <TextField
                  label="Discord"
                  name="discord"
                  placeholder="username"
                  defaultValue={me.discord ?? ''}
                  maxLength={32}
                />
              </div>
              <TextField
                label="Facebook link"
                name="fb_link"
                inputMode="url"
                placeholder="https://facebook.com/…"
                defaultValue={me.fb_link ?? ''}
                maxLength={255}
              />
              <TextField label="Interests" name="interests" defaultValue={me.interests ?? ''} />
            </Form>
          </Section>
        </>
      )}
    </Load>
  );
}
