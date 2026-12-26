import type { Metadata } from 'next';
import { Tools } from '@/features/tools/Tools';

export const metadata: Metadata = { title: 'Connected tools' };

export default function ToolsPage() {
  return <Tools />;
}
