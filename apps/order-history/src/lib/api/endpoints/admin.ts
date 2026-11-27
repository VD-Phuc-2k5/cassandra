import type { HttpClient } from '../http';
import type {
  ClusterInfo,
  CountResponse,
  ImportReport,
  ResyncResponse,
} from '../types';

export function createAdminApi(http: HttpClient) {
  return {
    cluster: () => http.get<ClusterInfo>('/api/admin/cluster'),
    countRows: (table: string) =>
      http.get<CountResponse>(`/api/admin/tables/${table}/count`),
    resyncOrder: (orderId: string) =>
      http.post<ResyncResponse>(`/api/admin/orders/${orderId}/resync`),
    exportCustomers: () => http.blob('/api/admin/export/customers.csv'),
    exportOrders: (day: string) =>
      http.blob('/api/admin/export/orders.csv', { day }),
    importCustomers: (file: File) => {
      const form = new FormData();
      form.append('file', file);
      return http.upload<ImportReport>('/api/admin/import/customers', form);
    },
  };
}
