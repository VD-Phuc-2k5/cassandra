import {
  currentToken,
  cursorReducer,
  initialCursor,
  pageNumber,
} from './cursor';

describe('cursorReducer', () => {
  it('đi tiếp bằng paging state và quay lại bằng stack', () => {
    let s = initialCursor;
    expect(currentToken(s)).toBeNull();
    s = cursorReducer(s, { type: 'forward', token: 'p2' });
    s = cursorReducer(s, { type: 'forward', token: 'p3' });
    expect(currentToken(s)).toBe('p3');
    expect(pageNumber(s)).toBe(3);
    s = cursorReducer(s, { type: 'back' });
    expect(currentToken(s)).toBe('p2');
    s = cursorReducer(cursorReducer(s, { type: 'back' }), { type: 'back' });
    expect(pageNumber(s)).toBe(1);
    expect(cursorReducer(s, { type: 'reset' })).toBe(initialCursor);
  });
});
