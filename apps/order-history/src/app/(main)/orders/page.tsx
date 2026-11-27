import type { Metadata } from 'next';
import { OrderSearchView } from '@/features/orders/order-search-view';

export const metadata: Metadata = { title: 'Tra cứu đơn hàng' };

export default function OrdersPage() {
  return <OrderSearchView />;
}
