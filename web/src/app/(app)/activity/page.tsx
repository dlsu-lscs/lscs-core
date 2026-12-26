import type { Metadata } from 'next';
import { Activity } from '@/features/activity/Activity';

export const metadata: Metadata = { title: 'Activity' };

export default function ActivityPage() {
  return <Activity />;
}
