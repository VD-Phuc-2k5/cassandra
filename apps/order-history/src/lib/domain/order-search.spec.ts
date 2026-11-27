import { searchRangeProblem } from './order-search';

describe('searchRangeProblem', () => {
  it('giới hạn số partition giống backend', () => {
    expect(searchRangeProblem('PENDING', 31)).toBeNull();
    expect(searchRangeProblem('PENDING', 32)).toMatch(/31 ngày/);
    expect(searchRangeProblem('', 7)).toBeNull();
    expect(searchRangeProblem('', 8)).toMatch(/7 ngày/);
    expect(searchRangeProblem('PENDING', 0)).toMatch(/không hợp lệ/);
  });
});
