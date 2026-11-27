/**
 * Phiên đăng nhập (token + người dùng) lưu trong localStorage.
 *
 * localStorage là "hệ thống bên ngoài React", nên store theo Observer pattern
 * và cung cấp đúng giao diện `subscribe` / `getSnapshot` mà `useSyncExternalStore` cần.
 * `getSnapshot` trả về CÙNG một object chừng nào dữ liệu không đổi (yêu cầu bắt buộc
 * của useSyncExternalStore, nếu không React render lặp vô hạn).
 */
import type { User } from '../api/types';

export interface Session {
  token: string;
  user: User;
}

/** Phần tối thiểu của `Storage` mà store cần — kiểm thử truyền bản giả vào. */
export type KeyValueStorage = Pick<
  Storage,
  'getItem' | 'setItem' | 'removeItem'
>;

export const SESSION_KEY = 'order-history.session';

type Listener = () => void;

export class SessionStore {
  private readonly listeners = new Set<Listener>();
  private readonly getStorage: () => KeyValueStorage | null;
  private cachedRaw: string | null = null;
  private cached: Session | null = null;

  constructor(getStorage: () => KeyValueStorage | null) {
    this.getStorage = getStorage;
  }

  subscribe = (listener: Listener): (() => void) => {
    this.listeners.add(listener);
    // Đăng xuất / đăng nhập ở tab khác => tab này cập nhật theo.
    const onStorage = (event: StorageEvent) => {
      if (event.key === SESSION_KEY) listener();
    };
    if (typeof window !== 'undefined') {
      window.addEventListener('storage', onStorage);
    }
    return () => {
      this.listeners.delete(listener);
      if (typeof window !== 'undefined') {
        window.removeEventListener('storage', onStorage);
      }
    };
  };

  getSnapshot = (): Session | null => {
    const raw = this.read();
    if (raw !== this.cachedRaw) {
      this.cachedRaw = raw;
      this.cached = parseSession(raw);
    }
    return this.cached;
  };

  token(): string | null {
    return this.getSnapshot()?.token ?? null;
  }

  save(session: Session): void {
    this.write((s) => s.setItem(SESSION_KEY, JSON.stringify(session)));
  }

  clear(): void {
    this.write((s) => s.removeItem(SESSION_KEY));
  }

  private read(): string | null {
    try {
      return this.getStorage()?.getItem(SESSION_KEY) ?? null;
    } catch {
      return null;
    }
  }

  private write(action: (storage: KeyValueStorage) => void): void {
    try {
      const storage = this.getStorage();
      if (storage) action(storage);
    } catch {
      // trình duyệt chặn storage (chế độ riêng tư...) => phiên chỉ không được lưu
    }
    this.listeners.forEach((listener) => listener());
  }
}

function parseSession(raw: string | null): Session | null {
  if (!raw) return null;
  try {
    const value = JSON.parse(raw) as Partial<Session>;
    return value.token && value.user ? (value as Session) : null;
  } catch {
    return null;
  }
}
