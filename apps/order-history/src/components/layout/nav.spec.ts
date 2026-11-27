import { isActive, visibleNav } from './nav';

describe('nav', () => {
  it('ẩn mục quản trị với STAFF', () => {
    const staff = visibleNav('STAFF').map((n) => n.href);
    expect(staff).not.toContain('/admin');
    expect(visibleNav('ADMIN').map((n) => n.href)).toContain('/admin');
  });

  it('đánh dấu mục đang mở', () => {
    expect(isActive('/', '/')).toBe(true);
    expect(isActive('/', '/customers')).toBe(false);
    expect(isActive('/customers', '/customers/abc')).toBe(true);
    expect(isActive('/orders', '/ordersx')).toBe(false);
  });
});
