'use client';

import { useQuery } from '@tanstack/react-query';
import { Load } from '@/components/Load';
import { PageTitle, Section } from '@/components/Section';
import { canSeePeople } from '@/lib/access';
import type { Me } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { catalogOptions, directoryOptions, meOptions } from '@/lib/queries';
import { OrgChart } from './OrgChart';

export function Dashboard() {
  return (
    <Load query={useQuery(meOptions)} what="your dashboard">
      {(me) => (
        <>
          <YourRecord me={me} />
          {canSeePeople(me) ? <Leaders me={me} /> : <Structure me={me} />}
        </>
      )}
    </Load>
  );
}

function YourRecord({ me }: { me: Me }) {
  return (
    <div className="grid gap-3">
      <div className="grid gap-1">
        <PageTitle>{me.full_name}</PageTitle>
        <p className="break-words text-muted-foreground">{me.email}</p>
      </div>
      {me.positions.length === 0 ? (
        <p>You’re a member of LSCS this year.</p>
      ) : (
        <ul className="grid gap-1">
          {me.positions.map((held) => (
            <li key={`${held.position} ${held.committee} ${held.area_name}`}>
              <span className="font-medium">
                {[held.position_name, held.committee_name ?? held.division_name, held.area_name]
                  .filter(Boolean)
                  .join(', ')}
              </span>{' '}
              <span className="text-muted-foreground">since {formatDate(held.starts_on)}</span>
            </li>
          ))}
        </ul>
      )}
      <p className="max-w-prose text-sm text-muted-foreground">
        LSCS tools use this to decide what you can do. If it’s wrong, ask the President, an EVP or a
        Technology VP to correct it.
      </p>
    </div>
  );
}

/** For people who can see the officer list. */
function Leaders({ me }: { me: Me }) {
  const catalog = useQuery(catalogOptions);
  return (
    <Load query={useQuery(directoryOptions())} what="who leads LSCS">
      {(directory) => (
        <Section title={`Who leads LSCS in ${directory.year.name}`}>
          <Load query={catalog} what="the committees">
            {(loaded) => <OrgChart me={me} catalog={loaded} officers={directory.officers} />}
          </Load>
        </Section>
      )}
    </Load>
  );
}

/** For everyone else: the same chart, without anyone's name. */
function Structure({ me }: { me: Me }) {
  return (
    <Section title="How LSCS is organized">
      <Load query={useQuery(catalogOptions)} what="the committees">
        {(catalog) => <OrgChart me={me} catalog={catalog} />}
      </Load>
    </Section>
  );
}
