import { AuthGuard } from '@/components/layout/auth-guard';

/** Mọi trang trong nhóm (main) cần đăng nhập và có thanh điều hướng. */
export default function MainLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return <AuthGuard>{children}</AuthGuard>;
}
