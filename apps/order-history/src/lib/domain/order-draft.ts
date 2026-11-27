/**
 * Đơn hàng đang soạn (trang "Tạo đơn hàng"): trạng thái + reducer thuần.
 * Tách khỏi component để kiểm thử và để component chỉ còn phần hiển thị.
 * Giới hạn khớp với backend (`MAX_ITEMS_PER_ORDER`, `MAX_QTY_PER_LINE`).
 */
import type { OrderItemInput, Product } from '../api/types';

export const MAX_LINES = 20;
export const MAX_QUANTITY = 99;

export interface DraftLine {
  /** Khóa ổn định cho React (không dùng chỉ số mảng). */
  key: number;
  productId: string;
  quantity: number;
}

export interface OrderDraft {
  lines: DraftLine[];
  nextKey: number;
}

export type DraftAction =
  | { type: 'add' }
  | { type: 'remove'; key: number }
  | { type: 'setProduct'; key: number; productId: string }
  | { type: 'setQuantity'; key: number; quantity: number };

export const emptyDraft = (): OrderDraft => ({
  lines: [{ key: 0, productId: '', quantity: 1 }],
  nextKey: 1,
});

export function draftReducer(
  draft: OrderDraft,
  action: DraftAction,
): OrderDraft {
  switch (action.type) {
    case 'add':
      if (draft.lines.length >= MAX_LINES) return draft;
      return {
        lines: [
          ...draft.lines,
          { key: draft.nextKey, productId: '', quantity: 1 },
        ],
        nextKey: draft.nextKey + 1,
      };
    case 'remove':
      if (draft.lines.length <= 1) return draft;
      return {
        ...draft,
        lines: draft.lines.filter((l) => l.key !== action.key),
      };
    case 'setProduct':
      return patchLine(draft, action.key, { productId: action.productId });
    case 'setQuantity':
      return patchLine(draft, action.key, { quantity: action.quantity });
  }
}

function patchLine(
  draft: OrderDraft,
  key: number,
  patch: Partial<DraftLine>,
): OrderDraft {
  return {
    ...draft,
    lines: draft.lines.map((l) => (l.key === key ? { ...l, ...patch } : l)),
  };
}

export type PriceList = ReadonlyMap<string, number>;

export const priceList = (products: Product[]): PriceList =>
  new Map(products.map((p) => [p.product_id, p.unit_price]));

export const lineTotal = (line: DraftLine, prices: PriceList): number =>
  (prices.get(line.productId) ?? 0) * line.quantity;

/** Tạm tính hiển thị cho người dùng — giá chính thức do backend tính lại. */
export const subtotal = (draft: OrderDraft, prices: PriceList): number =>
  draft.lines.reduce((sum, line) => sum + lineTotal(line, prices), 0);

/** Lỗi đầu tiên của bản nháp (null nếu hợp lệ) — báo sớm trước khi gửi backend. */
export function validateDraft(draft: OrderDraft): string | null {
  if (draft.lines.some((l) => !l.productId)) {
    return 'Chọn sản phẩm cho mọi dòng';
  }
  const ids = draft.lines.map((l) => l.productId);
  if (new Set(ids).size !== ids.length) {
    return 'Mỗi sản phẩm chỉ xuất hiện một dòng — tăng số lượng thay vì thêm dòng';
  }
  const badQuantity = draft.lines.some(
    (l) =>
      !Number.isInteger(l.quantity) ||
      l.quantity < 1 ||
      l.quantity > MAX_QUANTITY,
  );
  if (badQuantity) return `Số lượng mỗi dòng từ 1 đến ${MAX_QUANTITY}`;
  return null;
}

export const toItems = (draft: OrderDraft): OrderItemInput[] =>
  draft.lines.map((l) => ({ product_id: l.productId, quantity: l.quantity }));
