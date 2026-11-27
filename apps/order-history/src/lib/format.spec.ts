import { daysInclusive, todayVN } from './date';
import { formatDateTime, formatVnd, orDash, shortId } from './format';

describe('format', () => {
  it('định dạng tiền Việt Nam', () => {
    expect(formatVnd(1290000)).toBe('1.290.000 ₫');
    expect(formatVnd(null)).toBe('—');
    expect(formatVnd(0)).toBe('0 ₫');
  });

  it('hiển thị thời gian theo giờ Việt Nam', () => {
    // 18:30 UTC ngày 10/11 = 01:30 sáng 11/11 giờ VN
    expect(formatDateTime('2026-11-10T18:30:00Z')).toContain('11/11/2026');
    expect(formatDateTime(null)).toBe('—');
  });

  it('rút gọn mã và thay giá trị rỗng', () => {
    expect(shortId('bae936f8-26d1-41f1-a141-cdc27dda23a6')).toBe('bae936f8');
    expect(orDash('')).toBe('—');
    expect(orDash('x')).toBe('x');
  });
});

describe('date', () => {
  it('ngày nghiệp vụ theo giờ Việt Nam', () => {
    const lateEveningUtc = Date.parse('2026-11-10T18:30:00Z');
    expect(todayVN(0, lateEveningUtc)).toBe('2026-11-11');
    expect(todayVN(-6, lateEveningUtc)).toBe('2026-11-05');
  });

  it('đếm số ngày tính cả hai đầu', () => {
    expect(daysInclusive('2026-11-01', '2026-11-07')).toBe(7);
    expect(daysInclusive('2026-11-07', '2026-11-07')).toBe(1);
    expect(daysInclusive('2026-11-08', '2026-11-07')).toBe(0);
    expect(daysInclusive('', '2026-11-07')).toBe(0);
  });
});
