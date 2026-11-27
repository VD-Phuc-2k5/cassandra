import { SessionStore } from './session-store';

/** Store dùng chung cho cả ứng dụng; trên server (SSR) không có localStorage => luôn rỗng. */
export const sessionStore = new SessionStore(() =>
  typeof window === 'undefined' ? null : window.localStorage,
);

export type { Session } from './session-store';
