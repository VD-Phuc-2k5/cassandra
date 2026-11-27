/** Định dạng hiển thị (tiền, thời gian, mã) — hàm thuần. */
export const VN_TIME_ZONE = 'Asia/Ho_Chi_Minh';

const money = new Intl.NumberFormat('vi-VN');
const dateTimeFormat = new Intl.DateTimeFormat('vi-VN', {
  timeZone: VN_TIME_ZONE,
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
});

export function formatVnd(amount: number | null | undefined): string {
  return amount === null || amount === undefined
    ? '—'
    : `${money.format(amount)} ₫`;
}

export function formatDateTime(iso: string | null | undefined): string {
  return iso ? dateTimeFormat.format(new Date(iso)) : '—';
}

/** 8 ký tự đầu của UUID — đủ để nhận diện trên bảng. */
export const shortId = (id: string): string => id.slice(0, 8);

export const orDash = (value: string | null | undefined): string =>
  value ? value : '—';
