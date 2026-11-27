'use client';

import { useCallback, useState } from 'react';
import Link from 'next/link';
import {
  Button,
  CqlHint,
  EmptyRow,
  Feedback,
  Field,
  Input,
  Panel,
  Select,
  StatusBadge,
  Table,
  Td,
  Th,
} from '@/components/ui';
import { useLoadMore } from '@/hooks/use-load-more';
import { api, type OrderStatus } from '@/lib/api';
import { CQL } from '@/lib/cql';
import {
  isOrderStatus,
  ORDER_STATUSES,
  STATUS_LABEL,
} from '@/lib/domain/order-status';
import { paymentLabel } from '@/lib/domain/payment';
import { formatDateTime, formatVnd, shortId } from '@/lib/format';

interface Filter {
  from: string;
  to: string;
  status: OrderStatus | '';
}

const NO_FILTER: Filter = { from: '', to: '', status: '' };
const PAGE_SIZE = 10;

/** Đơn của một khách, mới nhất trước (bảng orders_by_customer) + bộ lọc + "Tải thêm". */
export function CustomerOrders({ customerId }: { customerId: string }) {
  const [filter, setFilter] = useState<Filter>(NO_FILTER);
  const fetchPage = useCallback(
    (token: string | null) =>
      api.customers.orders(customerId, {
        from: filter.from || undefined,
        to: filter.to || undefined,
        status: filter.status || undefined,
        page_size: PAGE_SIZE,
        page_token: token,
      }),
    [customerId, filter],
  );
  const { items, error, loading, hasMore, loadMore } = useLoadMore(fetchPage);
  const patch = (p: Partial<Filter>) => setFilter((f) => ({ ...f, ...p }));

  return (
    <Panel title="Đơn hàng của khách (mới nhất trước)">
      <div className="mb-3 flex flex-wrap items-end gap-2.5">
        <Field label="Từ ngày">
          <Input
            type="date"
            value={filter.from}
            onChange={(e) => patch({ from: e.target.value })}
          />
        </Field>
        <Field label="Đến ngày">
          <Input
            type="date"
            value={filter.to}
            onChange={(e) => patch({ to: e.target.value })}
          />
        </Field>
        <Field label="Trạng thái">
          <Select
            value={filter.status}
            onChange={(e) => {
              const v = e.target.value;
              patch({ status: isOrderStatus(v) ? v : '' });
            }}
          >
            <option value="">Tất cả</option>
            {ORDER_STATUSES.map((s) => (
              <option key={s} value={s}>
                {STATUS_LABEL[s]}
              </option>
            ))}
          </Select>
        </Field>
        <Button variant="ghost" onClick={() => setFilter(NO_FILTER)}>
          Xóa lọc
        </Button>
      </div>
      <CqlHint>
        {CQL.customerOrders({
          hasRange: Boolean(filter.from || filter.to),
          status: filter.status || undefined,
        })}
      </CqlHint>
      <Feedback error={error} />
      <Table>
        <thead>
          <tr>
            <Th>Ngày đặt</Th>
            <Th>Mã đơn</Th>
            <Th>Trạng thái</Th>
            <Th numeric>SL</Th>
            <Th>Thanh toán</Th>
            <Th numeric>Tổng tiền</Th>
          </tr>
        </thead>
        <tbody>
          {items.map((o) => (
            <tr key={o.order_id} className="hover:bg-brand-50">
              <Td>{formatDateTime(o.order_date)}</Td>
              <Td mono>
                <Link
                  className="text-brand-600 hover:underline"
                  href={`/orders/${o.order_id}`}
                >
                  {shortId(o.order_id)}
                </Link>
              </Td>
              <Td>
                <StatusBadge status={o.status} />
              </Td>
              <Td numeric>{o.item_count}</Td>
              <Td>{paymentLabel(o.payment_method)}</Td>
              <Td numeric>{formatVnd(o.total_amount)}</Td>
            </tr>
          ))}
          {!loading && items.length === 0 && (
            <EmptyRow colSpan={6}>Không có đơn hàng phù hợp</EmptyRow>
          )}
        </tbody>
      </Table>
      {hasMore && (
        <Button
          variant="ghost"
          size="sm"
          className="mt-3"
          disabled={loading}
          onClick={loadMore}
        >
          {loading ? 'Đang tải…' : 'Tải thêm'}
        </Button>
      )}
    </Panel>
  );
}
