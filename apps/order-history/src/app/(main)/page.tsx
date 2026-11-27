import type { Metadata } from 'next';
import { DashboardView } from '@/features/dashboard/dashboard-view';

export const metadata: Metadata = { title: 'Tổng quan' };

export default function DashboardPage() {
  return <DashboardView />;
}
