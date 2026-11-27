import type { HttpClient } from '../http';
import type {
  CreateOrderInput,
  DailyStats,
  OrderDetail,
  OrderStatus,
  StatusDayOrder,
  UpdateOrderInput,
} from '../types';

export interface OrderSearch {
  status?: OrderStatus;
  from: string;
  to?: string;
}

export function createOrdersApi(http: HttpClient) {
  return {
    search: ({ status, from, to }: OrderSearch) =>
      http.get<StatusDayOrder[]>('/api/orders', { status, from, to }),
    get: (id: string) => http.get<OrderDetail>(`/api/orders/${id}`),
    create: (input: CreateOrderInput) =>
      http.post<OrderDetail>('/api/orders', input),
    update: (id: string, input: UpdateOrderInput) =>
      http.patch<OrderDetail>(`/api/orders/${id}`, input),
    changeStatus: (id: string, newStatus: OrderStatus, note?: string) =>
      http.post<OrderDetail>(`/api/orders/${id}/status`, {
        new_status: newStatus,
        note: note || undefined,
      }),
    remove: (id: string) => http.delete(`/api/orders/${id}`),
    dashboard: (day: string, days: number) =>
      http.get<DailyStats[]>('/api/dashboard', { day, days }),
  };
}
