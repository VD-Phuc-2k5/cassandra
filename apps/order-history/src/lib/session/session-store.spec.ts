import type { User } from '../api/types';
import {
  SESSION_KEY,
  SessionStore,
  type KeyValueStorage,
} from './session-store';

function memoryStorage(): KeyValueStorage & { data: Map<string, string> } {
  const data = new Map<string, string>();
  return {
    data,
    getItem: (k) => data.get(k) ?? null,
    setItem: (k, v) => void data.set(k, v),
    removeItem: (k) => void data.delete(k),
  };
}

const user: User = {
  user_id: '00000000-0000-0000-0000-000000000001',
  username: 'admin',
  role: 'ADMIN',
  active: true,
};

describe('SessionStore', () => {
  it('lưu, đọc và xóa phiên; báo cho người đăng ký', () => {
    const storage = memoryStorage();
    const store = new SessionStore(() => storage);
    const listener = jest.fn();
    const unsubscribe = store.subscribe(listener);

    expect(store.getSnapshot()).toBeNull();
    store.save({ token: 't1', user });
    expect(store.token()).toBe('t1');
    expect(store.getSnapshot()?.user.username).toBe('admin');
    store.clear();
    expect(store.getSnapshot()).toBeNull();
    expect(listener).toHaveBeenCalledTimes(2);

    unsubscribe();
    store.save({ token: 't2', user });
    expect(listener).toHaveBeenCalledTimes(2);
  });

  it('getSnapshot trả cùng object khi dữ liệu không đổi (yêu cầu của useSyncExternalStore)', () => {
    const storage = memoryStorage();
    const store = new SessionStore(() => storage);
    store.save({ token: 't', user });
    expect(store.getSnapshot()).toBe(store.getSnapshot());
  });

  it('dữ liệu hỏng hoặc thiếu trường => coi như chưa đăng nhập', () => {
    const storage = memoryStorage();
    const store = new SessionStore(() => storage);
    storage.data.set(SESSION_KEY, '{not json');
    expect(store.getSnapshot()).toBeNull();
    storage.data.set(SESSION_KEY, JSON.stringify({ token: 'x' }));
    expect(store.getSnapshot()).toBeNull();
  });

  it('không có storage (SSR) thì không lỗi', () => {
    const store = new SessionStore(() => null);
    expect(store.getSnapshot()).toBeNull();
    expect(() => store.save({ token: 't', user })).not.toThrow();
  });
});
