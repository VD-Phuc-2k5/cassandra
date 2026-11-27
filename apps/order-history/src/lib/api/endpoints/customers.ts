import type { HttpClient } from '../http';
import type {
  Customer,
  CustomerInput,
  CustomerOrder,
  OrderStatus,
  Page,
} from '../types';

export interface CustomerOrdersFilter {
  from?: string;
  to?: string;
  status?: OrderStatus;
  page_size?: number;
  page_token?: string | null;
}

export function createCustomersApi(http: HttpClient) {
  return {
    list: (pageSize: number, pageToken?: string | null) =>
      http.get<Page<Customer>>('/api/customers', {
        page_size: pageSize,
        page_token: pageToken,
      }),
    get: (id: string) => http.get<Customer>(`/api/customers/${id}`),
    findByEmail: (email: string) =>
      http.get<Customer>('/api/customers/lookup', { email }),
    create: (input: CustomerInput) =>
      http.post<Customer>('/api/customers', input),
    update: (id: string, input: CustomerInput) =>
      http.put<Customer>(`/api/customers/${id}`, input),
    remove: (id: string) => http.delete(`/api/customers/${id}`),
    orders: (id: string, filter: CustomerOrdersFilter) =>
      http.get<Page<CustomerOrder>>(`/api/customers/${id}/orders`, {
        ...filter,
      }),
  };
}
