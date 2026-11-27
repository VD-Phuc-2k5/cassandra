/**
 * Phân trang kiểu Cassandra: không có OFFSET, chỉ có "paging state" để đi TIẾP.
 * Muốn quay lại trang trước => lưu chồng (stack) các token đã đi qua.
 * Phần logic là hàm thuần để kiểm thử độc lập.
 */
export interface CursorStack {
  /** Token của từng trang đã mở; phần tử cuối là trang hiện tại (`null` = trang đầu). */
  tokens: Array<string | null>;
}

export type CursorAction =
  { type: 'forward'; token: string } | { type: 'back' } | { type: 'reset' };

export const initialCursor: CursorStack = { tokens: [null] };

export function cursorReducer(
  state: CursorStack,
  action: CursorAction,
): CursorStack {
  switch (action.type) {
    case 'forward':
      return { tokens: [...state.tokens, action.token] };
    case 'back':
      return state.tokens.length > 1
        ? { tokens: state.tokens.slice(0, -1) }
        : state;
    case 'reset':
      return initialCursor;
  }
}

export const currentToken = (s: CursorStack) => s.tokens[s.tokens.length - 1];
export const pageNumber = (s: CursorStack) => s.tokens.length;
