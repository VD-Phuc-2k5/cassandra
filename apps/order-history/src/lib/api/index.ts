/**
 * Composition root của tầng API phía client: lắp HttpClient với phiên đăng nhập.
 * Component chỉ import `api` — không gọi `fetch`, không tự gắn token.
 */
import { sessionStore } from '../session';
import { createAdminApi } from './endpoints/admin';
import { createCustomersApi } from './endpoints/customers';
import { createOrdersApi } from './endpoints/orders';
import { createSystemApi } from './endpoints/system';
import { createUsersApi } from './endpoints/users';
import { HttpClient } from './http';

export function createApi(http: HttpClient) {
  return {
    system: createSystemApi(http),
    customers: createCustomersApi(http),
    orders: createOrdersApi(http),
    users: createUsersApi(http),
    admin: createAdminApi(http),
  };
}

export type Api = ReturnType<typeof createApi>;

export const api: Api = createApi(
  new HttpClient({
    getToken: () => sessionStore.token(),
    onUnauthorized: () => sessionStore.clear(),
  }),
);

export { ApiError, errorMessage } from './http';
export type * from './types';
