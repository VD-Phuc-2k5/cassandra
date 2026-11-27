import type { Metadata } from 'next';
import { CustomerDetailView } from '@/features/customers/customer-detail-view';

export const metadata: Metadata = { title: 'Chi tiết khách hàng' };

/** Next.js 16: `params` là Promise. */
export default async function CustomerPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  return <CustomerDetailView customerId={id} />;
}
