import type { DailyStats, OrderStatus } from '@/lib/api';

export interface DashboardSummary {
  totalOrders: number;
  totalRevenue: number;
  /** Ngày cuối của khoảng (ngày được chọn). */
  lastDay: DailyStats | null;
  /** Số đơn lớn nhất trong một ngày — để tính chiều cao cột biểu đồ. */
  maxDailyOrders: number;
}

export function summarize(stats: DailyStats[]): DashboardSummary {
  return {
    totalOrders: stats.reduce((sum, d) => sum + d.total_orders, 0),
    totalRevenue: stats.reduce((sum, d) => sum + d.total_revenue, 0),
    lastDay: stats.at(-1) ?? null,
    maxDailyOrders: Math.max(1, ...stats.map((d) => d.total_orders)),
  };
}

export function countOf(day: DailyStats | null, status: OrderStatus): number {
  return day?.by_status.find((s) => s.status === status)?.order_count ?? 0;
}
