import type { DailyStats } from '@/lib/api';
import { countOf, summarize } from './summary';

const day = (
  d: string,
  orders: number,
  revenue: number,
  pending = 0,
): DailyStats => ({
  day: d,
  total_orders: orders,
  total_revenue: revenue,
  by_status: [{ status: 'PENDING', order_count: pending, revenue: 0 }],
});

describe('summarize', () => {
  it('cộng dồn số đơn, doanh thu và lấy ngày cuối', () => {
    const s = summarize([
      day('2026-11-01', 3, 100),
      day('2026-11-02', 5, 200, 2),
    ]);
    expect(s.totalOrders).toBe(8);
    expect(s.totalRevenue).toBe(300);
    expect(s.lastDay?.day).toBe('2026-11-02');
    expect(s.maxDailyOrders).toBe(5);
    expect(countOf(s.lastDay, 'PENDING')).toBe(2);
    expect(countOf(s.lastDay, 'DELIVERED')).toBe(0);
  });

  it('không chia cho 0 khi không có đơn', () => {
    expect(summarize([]).maxDailyOrders).toBe(1);
    expect(summarize([]).lastDay).toBeNull();
  });
});
