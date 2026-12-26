import type { Metadata } from 'next';
import { People } from '@/features/people/People';

export const metadata: Metadata = { title: 'People' };

export default function PeoplePage() {
  return <People />;
}
