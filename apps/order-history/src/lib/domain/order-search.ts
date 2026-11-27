import type { OrderStatus } from '../api/types';

/** Khớp giới hạn của backend (`MAX_DAYS_WITH_STATUS`, `MAX_DAYS_ALL_STATUSES`):
 *  số ngày quyết định số partition orders_by_status_day phải đọc. */
export const MAX_SEARCH_DAYS = { oneStatus: 31, allStatuses: 7 } as const;

export function searchRangeProblem(
  status: OrderStatus | '',
  days: number,
): string | null {
  if (days === 0) return 'Khoảng ngày không hợp lệ';
  const limit = status
    ? MAX_SEARCH_DAYS.oneStatus
    : MAX_SEARCH_DAYS.allStatuses;
  return days > limit
    ? `Tối đa ${limit} ngày khi ${status ? 'chọn 1 trạng thái' : 'tìm mọi trạng thái'}`
    : null;
}
