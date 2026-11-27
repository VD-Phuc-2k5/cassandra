import type { Role } from '@/lib/api';

export interface NavItem {
  href: string;
  label: string;
  /** Vai trò được thấy mục này; bỏ trống = mọi người dùng. */
  roles?: readonly Role[];
}

export const NAV_ITEMS: readonly NavItem[] = [
  { href: '/', label: 'Tổng quan' },
  { href: '/customers', label: 'Khách hàng' },
  { href: '/orders', label: 'Tra cứu đơn hàng' },
  { href: '/users', label: 'Người dùng', roles: ['ADMIN'] },
  { href: '/admin', label: 'Quản trị dữ liệu', roles: ['ADMIN'] },
];

export const visibleNav = (role: Role): NavItem[] =>
  NAV_ITEMS.filter((item) => !item.roles || item.roles.includes(role));

export const isActive = (href: string, pathname: string): boolean =>
  href === '/'
    ? pathname === '/'
    : pathname === href || pathname.startsWith(`${href}/`);
