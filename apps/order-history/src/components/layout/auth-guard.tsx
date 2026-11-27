'use client';

import { createContext, useContext, useEffect } from 'react';
import { useRouter } from 'next/navigation';
import { Alert, Loading } from '@/components/ui';
import { useHydrated, useSession } from '@/hooks/use-session';
import type { Role, User } from '@/lib/api';
import { AppShell } from './app-shell';

const CurrentUserContext = createContext<User | null>(null);

/** Người dùng đã đăng nhập — chỉ dùng bên trong `<AuthGuard>`. */
export function useCurrentUser(): User {
  const user = useContext(CurrentUserContext);
  if (!user) throw new Error('useCurrentUser() phải nằm trong <AuthGuard>');
  return user;
}

/**
 * Chặn mọi trang bên trong khi chưa đăng nhập (chuyển về /login), và cung cấp
 * người dùng hiện tại qua Context để trang con không phải tự đọc localStorage.
 * Đăng xuất hoặc token bị backend từ chối => phiên bị xóa => tự chuyển về /login.
 */
export function AuthGuard({ children }: { children: React.ReactNode }) {
  const hydrated = useHydrated();
  const session = useSession();
  const router = useRouter();

  useEffect(() => {
    if (hydrated && !session) router.replace('/login');
  }, [hydrated, session, router]);

  if (!hydrated || !session) return <Loading />;

  return (
    <CurrentUserContext.Provider value={session.user}>
      <AppShell user={session.user}>{children}</AppShell>
    </CurrentUserContext.Provider>
  );
}

/** Ẩn nội dung với người không đủ quyền (backend vẫn kiểm tra lại quyền ở mỗi API). */
export function RequireRole({
  role,
  children,
}: {
  role: Role;
  children: React.ReactNode;
}) {
  const user = useCurrentUser();
  if (user.role !== role) {
    return (
      <Alert tone="error">Chức năng này chỉ dành cho tài khoản {role}.</Alert>
    );
  }
  return <>{children}</>;
}
