import type { Metadata } from 'next';
import { NewOrderView } from '@/features/orders/new-order-view';

export const metadata: Metadata = { title: 'Tạo đơn hàng' };

export default async function NewOrderPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  return <NewOrderView customerId={id} />;
}
