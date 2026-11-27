'use client';

import { useSyncExternalStore } from 'react';
import { sessionStore, type Session } from '@/lib/session';

const noopSubscribe = () => () => undefined;

/** Phiên hiện tại; tự render lại khi đăng nhập/đăng xuất (kể cả ở tab khác). */
export function useSession(): Session | null {
  return useSyncExternalStore(
    sessionStore.subscribe,
    sessionStore.getSnapshot,
    () => null,
  );
}

/**
 * `false` khi render trên server và lần hydrate đầu, `true` sau đó.
 * Dùng để phân biệt "chưa đăng nhập" với "chưa đọc được localStorage".
 */
export function useHydrated(): boolean {
  return useSyncExternalStore(
    noopSubscribe,
    () => true,
    () => false,
  );
}
