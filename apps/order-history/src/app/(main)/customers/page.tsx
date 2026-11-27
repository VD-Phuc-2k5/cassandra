import type { Metadata } from 'next';
import { CustomerListView } from '@/features/customers/customer-list-view';

export const metadata: Metadata = { title: 'Khách hàng' };

export default function CustomersPage() {
  return <CustomerListView />;
}
