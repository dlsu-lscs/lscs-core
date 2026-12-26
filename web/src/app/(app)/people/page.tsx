import type { Metadata } from 'next';
import { People } from '@/features/people/People';

export const metadata: Metadata = { title: 'People' };

/** An address like /people?committee=SI opens with only that committee's officers. */
export default async function PeoplePage({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const { committee, division } = await searchParams;
  const place =
    (committee && `committee ${committee}`) || (division && `division ${division}`) || '';
  return <People key={place} place={place} />;
}
