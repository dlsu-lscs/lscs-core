import type { Metadata } from 'next';
import { NewApiKey } from '@/features/api-keys/NewApiKey';

export const metadata: Metadata = { title: 'New API key' };

export default function RequestKeyPage() {
  return <NewApiKey />;
}
