/**
 * Kiểu dữ liệu của API — KHÔNG viết tay mà lấy từ `schema.d.ts`,
 * file được sinh tự động từ tài liệu OpenAPI (Swagger) của backend:
 *
 *   pnpm nx run order-history:gen-api
 *
 * Backend đổi hợp đồng API => sinh lại => TypeScript báo lỗi ở mọi chỗ dùng sai.
 */
import type { components } from './schema';

type Schemas = components['schemas'];

export type OrderStatus = Schemas['OrderStatus'];
export type PaymentMethod = Schemas['PaymentMethod'];
export type Role = Schemas['Role'];

export type Customer = Schemas['Customer'];
export type CustomerInput = Schemas['CustomerInput'];
export type CustomerOrder = Schemas['CustomerOrder'];

export type Order = Schemas['Order'];
export type OrderItem = Schemas['OrderItem'];
export type OrderDetail = Schemas['OrderDetail'];
export type HistoryEvent = Schemas['HistoryEvent'];
export type StatusDayOrder = Schemas['StatusDayOrder'];
export type CreateOrderInput = Schemas['CreateOrderInput'];
export type UpdateOrderInput = Schemas['UpdateOrderInput'];
export type OrderItemInput = Schemas['OrderItemInput'];
export type Product = Schemas['Product'];
export type DailyStats = Schemas['DailyStats'];
export type StatusCount = Schemas['StatusCount'];

export type User = Schemas['User'];
export type CreateUserInput = Schemas['CreateUserInput'];
export type UpdateUserInput = Schemas['UpdateUserInput'];
export type LoginResponse = Schemas['LoginResponse'];

export type HealthResponse = Schemas['HealthResponse'];
export type ClusterInfo = Schemas['ClusterInfo'];
export type CountResponse = Schemas['CountResponse'];
export type ResyncResponse = Schemas['ResyncResponse'];
export type ImportReport = Schemas['ImportReport'];
export type ErrorBody = Schemas['ErrorBody'];

/** Một trang kết quả phân trang bằng paging state của Cassandra. */
export interface Page<T> {
  items: T[];
  next_page_token?: string | null;
}
