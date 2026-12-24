import type { Metadata } from 'next';
import { Deputies } from '@/features/deputies/Deputies';

export const metadata: Metadata = { title: 'Deputies' };

export default function DeputiesPage() {
  return <Deputies />;
}
