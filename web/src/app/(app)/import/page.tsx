import type { Metadata } from 'next';
import { ImportList } from '@/features/import/ImportList';

export const metadata: Metadata = { title: 'Import' };

export default function ImportPage() {
  return <ImportList />;
}
