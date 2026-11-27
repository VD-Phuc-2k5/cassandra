import type { Metadata } from 'next';
import { OrderDetailView } from '@/features/orders/order-detail-view';

export const metadata: Metadata = { title: 'Chi tiết đơn hàng' };

export default async function OrderPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  return <OrderDetailView orderId={id} />;
}
