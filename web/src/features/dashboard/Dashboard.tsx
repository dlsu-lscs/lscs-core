'use client';

import { useQuery } from '@tanstack/react-query';
import Link from 'next/link';
import type { ReactNode } from 'react';
import type { IconType } from 'react-icons';
import { FiBookOpen, FiMail, FiUser } from 'react-icons/fi';
import { Details } from '@/components/Details';
import { Load } from '@/components/Load';
import { PageTitle } from '@/components/Section';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { meOptions } from '@/lib/queries';

export function Dashboard() {
  return (
    <Load query={useQuery(meOptions)} what="your dashboard">
      {(me) => (
        <>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <PageTitle>Welcome back, {me.nickname || me.full_name}</PageTitle>
            <Button variant="outline" asChild>
              <Link href="/profile">Edit profile</Link>
            </Button>
          </div>
          <div className="grid gap-4 @3xl/main:grid-cols-3">
            <InfoCard title="In LSCS" icon={FiUser}>
              <Details
                items={[
                  ['Position', me.position_name],
                  ['Committee', me.committee_name],
                  ['Division', me.division_name],
                  ['House', me.house_name],
                ]}
              />
            </InfoCard>
            <InfoCard title="Contact" icon={FiMail}>
              <Details
                items={[
                  ['Email', me.email],
                  ['Telegram', me.telegram],
                  ['Discord', me.discord],
                ]}
              />
            </InfoCard>
            <InfoCard title="Academic" icon={FiBookOpen}>
              <Details
                items={[
                  ['College', me.college],
                  ['Program', me.program],
                ]}
              />
            </InfoCard>
          </div>
        </>
      )}
    </Load>
  );
}

function InfoCard({
  title,
  icon: Icon,
  children,
}: {
  title: string;
  icon: IconType;
  children: ReactNode;
}) {
  return (
    // Its own container, so the details inside stack when the card is narrow.
    <Card className="@container/main gap-4 py-4 shadow-xs">
      <CardHeader className="px-4">
        <CardTitle>
          <h2>{title}</h2>
        </CardTitle>
        <CardAction>
          <Icon aria-hidden className="size-4 text-muted-foreground" />
        </CardAction>
      </CardHeader>
      <CardContent className="px-4">{children}</CardContent>
    </Card>
  );
}
