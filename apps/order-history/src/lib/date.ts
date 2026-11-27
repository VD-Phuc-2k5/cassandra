/** Ngày nghiệp vụ theo giờ Việt Nam, dạng `YYYY-MM-DD` (khớp cột `order_day`). */
import { VN_TIME_ZONE } from './format';

const DAY_MS = 86_400_000;
const isoDay = new Intl.DateTimeFormat('en-CA', { timeZone: VN_TIME_ZONE });

export function todayVN(offsetDays = 0, now: number = Date.now()): string {
  return isoDay.format(new Date(now + offsetDays * DAY_MS));
}

/** Số ngày trong khoảng [from, to] (tính cả hai đầu); 0 nếu khoảng sai. */
export function daysInclusive(from: string, to: string): number {
  const diff = Date.parse(to) - Date.parse(from);
  if (Number.isNaN(diff) || diff < 0) return 0;
  return Math.round(diff / DAY_MS) + 1;
}
