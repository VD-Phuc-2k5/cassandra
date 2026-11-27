import type { PaymentMethod } from '../api/types';

export const PAYMENT_METHODS: readonly PaymentMethod[] = [
  'COD',
  'BANK_TRANSFER',
  'E_WALLET',
  'CREDIT_CARD',
];

export const PAYMENT_LABEL: Record<PaymentMethod, string> = {
  COD: 'Thanh toán khi nhận hàng',
  BANK_TRANSFER: 'Chuyển khoản',
  E_WALLET: 'Ví điện tử',
  CREDIT_CARD: 'Thẻ tín dụng',
};

export function paymentLabel(method: PaymentMethod | null | undefined): string {
  return method ? PAYMENT_LABEL[method] : '—';
}
