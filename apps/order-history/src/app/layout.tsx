import type { Metadata } from 'next';
import './global.css';

export const metadata: Metadata = {
  title: {
    default: 'Order History — Cassandra',
    template: '%s · Order History',
  },
  description:
    'Ứng dụng minh họa quản lý lịch sử đơn hàng trên Apache Cassandra',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="vi" suppressHydrationWarning>
      <body>{children}</body>
    </html>
  );
}
