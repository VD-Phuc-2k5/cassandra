import type { Metadata } from 'next';
import { RequireRole } from '@/components/layout/auth-guard';
import { UsersView } from '@/features/users/users-view';

export const metadata: Metadata = { title: 'Người dùng' };

export default function UsersPage() {
  return (
    <RequireRole role="ADMIN">
      <UsersView />
    </RequireRole>
  );
}
