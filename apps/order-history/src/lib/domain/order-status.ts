import type { OrderStatus } from '../api/types';

/** Thứ tự hiển thị — cùng thứ tự với enum của backend. */
export const ORDER_STATUSES: readonly OrderStatus[] = [
  'PENDING',
  'CONFIRMED',
  'PROCESSING',
  'SHIPPING',
  'DELIVERED',
  'CANCELLED',
  'RETURNED',
];

export const STATUS_LABEL: Record<OrderStatus, string> = {
  PENDING: 'Chờ xác nhận',
  CONFIRMED: 'Đã xác nhận',
  PROCESSING: 'Đang xử lý',
  SHIPPING: 'Đang giao',
  DELIVERED: 'Đã giao',
  CANCELLED: 'Đã hủy',
  RETURNED: 'Trả hàng',
};

/** Lớp màu Tailwind cho huy hiệu trạng thái. `Record` bắt buộc đủ mọi trạng thái. */
export const STATUS_TONE: Record<OrderStatus, string> = {
  PENDING: 'bg-amber-100 text-amber-800',
  CONFIRMED: 'bg-blue-100 text-blue-700',
  PROCESSING: 'bg-violet-100 text-violet-700',
  SHIPPING: 'bg-cyan-100 text-cyan-800',
  DELIVERED: 'bg-emerald-100 text-emerald-700',
  CANCELLED: 'bg-red-100 text-red-700',
  RETURNED: 'bg-orange-100 text-orange-800',
};

/** Khớp quy tắc backend (`OrderStatus::is_editable`). */
export function isEditable(status: OrderStatus): boolean {
  return status === 'PENDING' || status === 'CONFIRMED';
}

/** Khớp quy tắc backend (`OrderStatus::is_deletable`). */
export function isDeletable(status: OrderStatus): boolean {
  return status === 'PENDING' || status === 'CANCELLED';
}

export function isOrderStatus(value: string): value is OrderStatus {
  return (ORDER_STATUSES as readonly string[]).includes(value);
}
