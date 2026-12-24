'use client';

import { useQuery } from '@tanstack/react-query';
import { Details } from '@/components/Details';
import { Load } from '@/components/Load';
import { PageTitle, Section } from '@/components/Section';
import { formatDate } from '@/lib/format';
import { meOptions } from '@/lib/queries';

export function Dashboard() {
  return (
    <Load query={useQuery(meOptions)} what="your dashboard">
      {(me) => (
        <>
          <div className="grid gap-1">
            <PageTitle>Welcome back, {me.full_name}</PageTitle>
            <p className="text-muted-foreground">{me.email}</p>
          </div>
          <Section title={me.positions.length > 1 ? 'Your positions' : 'Your position'}>
            {me.positions.length === 0 && <p>You’re a member of LSCS this year.</p>}
            <ul className="grid gap-4 @3xl/main:grid-cols-2">
              {me.positions.map((held) => (
                <li
                  key={`${held.position} ${held.committee} ${held.area_name}`}
                  className="@container/main grid gap-4 rounded-lg border bg-card p-4 shadow-xs"
                >
                  <h3 className="font-semibold">{held.position_name}</h3>
                  <Details
                    items={[
                      ...(held.committee_name
                        ? [['Committee', held.committee_name] as [string, string]]
                        : []),
                      ...(held.area_name ? [['Area', held.area_name] as [string, string]] : []),
                      ...(held.division_name
                        ? [['Division', held.division_name] as [string, string]]
                        : []),
                      ['Since', formatDate(held.starts_on)],
                    ]}
                  />
                </li>
              ))}
            </ul>
            <p className="text-sm text-muted-foreground">
              If something here is wrong, ask your head to correct it.
            </p>
          </Section>
        </>
      )}
    </Load>
  );
}
