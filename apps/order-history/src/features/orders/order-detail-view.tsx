'use client';

import { useCallback } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useCurrentUser } from '@/components/layout/auth-guard';
import {
  Button,
  CqlHint,
  Feedback,
  Grid2,
  Loading,
  PageHeader,
  Panel,
  StatusBadge,
} from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { useAsync } from '@/hooks/use-async';
import { api, type OrderDetail } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { isDeletable } from '@/lib/domain/order-status';
import { formatDateTime } from '@/lib/format';
import { OrderInfoPanel } from './order-info-panel';
import { OrderItemsTable } from './order-items-table';
import { StatusTimeline } from './status-timeline';
import { StatusTransitionPanel } from './status-transition-panel';

export function OrderDetailView({ orderId }: { orderId: string }) {
  const router = useRouter();
  const user = useCurrentUser();
  const loader = useCallback(() => api.orders.get(orderId), [orderId]);
  const { data: detail, error, reload, setData } = useAsync(loader);
  const action = useAction();

  if (!detail) return error ? <Feedback error={error} /> : <Loading />;
  const order = detail.order;

  /**
   * Mọi thao tác ghi đi qua đây: thành công => hiển thị dữ liệu mới backend trả về;
   * thất bại (ví dụ xung đột LWT vì người khác vừa đổi trạng thái) => tải lại trạng thái thật.
   */
  async function mutate(
    label: string,
    write: () => Promise<OrderDetail>,
  ): Promise<boolean> {
    const updated = await action.run(write, label);
    if (updated) setData(updated);
    else reload();
    return updated !== undefined;
  }

  async function handleDelete() {
    const ok = window.confirm(
      'Xóa đơn hàng ở MỌI bảng (orders_by_id, orders_by_customer, orders_by_status_day, items, history)?',
    );
    if (!ok) return;
    const done = await action.run(() =>
      api.orders.remove(order.order_id).then(() => true),
    );
    if (done) router.push(`/customers/${order.customer_id}`);
  }

  return (
    <>
      <PageHeader
        breadcrumb={
          <>
            <Link
              className="text-brand-600"
              href={`/customers/${order.customer_id}`}
            >
              {order.customer_name ?? 'Khách hàng'}
            </Link>{' '}
            / Đơn hàng
          </>
        }
        title={
          <>
            Đơn <span className="font-mono text-lg">{order.order_id}</span>
          </>
        }
        description={
          <>
            <StatusBadge status={order.status} /> · đặt lúc{' '}
            {formatDateTime(order.order_date)}
          </>
        }
        actions={
          user.role === 'ADMIN' &&
          isDeletable(order.status) && (
            <Button
              variant="danger"
              disabled={action.busy}
              onClick={handleDelete}
            >
              Xóa đơn
            </Button>
          )
        }
      />
      <Feedback error={action.error} success={action.success} />

      <Grid2>
        <OrderInfoPanel
          order={order}
          busy={action.busy}
          onSave={(input) =>
            mutate(
              'Đã lưu (LWT: UPDATE orders_by_id ... IF status = <trạng thái đã đọc>)',
              () => api.orders.update(order.order_id, input),
            )
          }
        />
        <StatusTransitionPanel
          current={order.status}
          allowed={detail.allowed_next_statuses}
          busy={action.busy}
          onChange={(next, note, label) =>
            mutate(label, () =>
              api.orders.changeStatus(order.order_id, next, note),
            )
          }
        />
      </Grid2>

      <Panel title={`Sản phẩm (${detail.items.length} dòng)`}>
        <OrderItemsTable items={detail.items} />
        <CqlHint>{CQL.orderItems}</CqlHint>
      </Panel>

      <Panel
        title={`Lịch sử trạng thái (${detail.history.length} sự kiện, mới nhất trước)`}
      >
        <StatusTimeline events={detail.history} />
        <CqlHint>{CQL.orderHistory}</CqlHint>
      </Panel>
    </>
  );
}
