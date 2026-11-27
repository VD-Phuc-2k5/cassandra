import type { Metadata } from 'next';
import { RequireRole } from '@/components/layout/auth-guard';
import { AdminView } from '@/features/admin/admin-view';

export const metadata: Metadata = { title: 'Quản trị dữ liệu' };

export default function AdminPage() {
  return (
    <RequireRole role="ADMIN">
      <AdminView />
    </RequireRole>
  );
}
