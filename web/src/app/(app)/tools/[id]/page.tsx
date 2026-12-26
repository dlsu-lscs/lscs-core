import type { Metadata } from 'next';
import { ToolDetails } from '@/features/tools/ToolDetails';

export const metadata: Metadata = { title: 'Connected tool' };

export default async function ToolPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <ToolDetails id={id} />;
}
