'use client';

import { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import {
  Button,
  CqlHint,
  EmptyRow,
  Feedback,
  Field,
  Input,
  PageHeader,
  Panel,
  Select,
  StatusBadge,
  Table,
  Td,
  Th,
  Toolbar,
} from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { api, type OrderStatus, type StatusDayOrder } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { daysInclusive, todayVN } from '@/lib/date';
import { MAX_SEARCH_DAYS, searchRangeProblem } from '@/lib/domain/order-search';
import {
  isOrderStatus,
  ORDER_STATUSES,
  STATUS_LABEL,
} from '@/lib/domain/order-status';
import { formatDateTime, formatVnd, shortId } from '@/lib/format';
import { isUuid } from '@/lib/validation';

export function OrderSearchView() {
  return (
    <>
      <PageHeader
        title="Tra cứu đơn hàng"
        description="Theo mã đơn, hoặc theo trạng thái + ngày tạo đơn"
      />
      <OrderIdLookup />
      <StatusDaySearch />
    </>
  );
}

function OrderIdLookup() {
  const router = useRouter();
  const [orderId, setOrderId] = useState('');
  const [error, setError] = useState<string | null>(null);

  return (
    <Panel title="Theo mã đơn">
      <Toolbar
        onSubmit={(e) => {
          e.preventDefault();
          const id = orderId.trim();
          if (isUuid(id)) router.push(`/orders/${id}`);
          else setError('Mã đơn phải có dạng UUID');
        }}
      >
        <Field label="Mã đơn (UUID)" className="flex-1">
          <Input
            value={orderId}
            onChange={(e) => {
              setOrderId(e.target.value);
              setError(null);
            }}
            placeholder="bae936f8-26d1-41f1-a141-cdc27dda23a6"
          />
        </Field>
        <Button type="submit">Xem</Button>
      </Toolbar>
      <Feedback error={error} />
      <CqlHint>{CQL.orderById}</CqlHint>
    </Panel>
  );
}

function StatusDaySearch() {
  const [status, setStatus] = useState<OrderStatus | ''>('PENDING');
  const [from, setFrom] = useState(() => todayVN(-6));
  const [to, setTo] = useState(() => todayVN());
  const [rows, setRows] = useState<StatusDayOrder[] | null>(null);
  const { busy, error, run } = useAction();

  const days = daysInclusive(from, to);
  const problem = searchRangeProblem(status, days);

  async function search(event: React.FormEvent) {
    event.preventDefault();
    const result = await run(() =>
      api.orders.search({ status: status || undefined, from, to }),
    );
    setRows(result ?? null);
  }

  return (
    <Panel title="Theo trạng thái và ngày">
      <Toolbar onSubmit={search}>
        <Field label="Trạng thái">
          <Select
            value={status}
            onChange={(e) =>
              setStatus(isOrderStatus(e.target.value) ? e.target.value : '')
            }
          >
            <option value="">
              Tất cả (tối đa {MAX_SEARCH_DAYS.allStatuses} ngày)
            </option>
            {ORDER_STATUSES.map((s) => (
              <option key={s} value={s}>
                {STATUS_LABEL[s]}
              </option>
            ))}
          </Select>
        </Field>
        <Field label="Từ ngày">
          <Input
            type="date"
            value={from}
            onChange={(e) => setFrom(e.target.value)}
          />
        </Field>
        <Field label="Đến ngày">
          <Input
            type="date"
            value={to}
            onChange={(e) => setTo(e.target.value)}
          />
        </Field>
        <Button type="submit" disabled={busy || problem !== null}>
          {busy ? 'Đang tìm…' : 'Tìm'}
        </Button>
      </Toolbar>
      {problem && <p className="text-amber-700">{problem}</p>}
      <CqlHint>
        {CQL.orderSearch(status ? 1 : ORDER_STATUSES.length, days)}
      </CqlHint>
      <Feedback error={error} />
      {rows && <SearchResults rows={rows} />}
    </Panel>
  );
}

function SearchResults({ rows }: { rows: StatusDayOrder[] }) {
  const total = rows.reduce((sum, r) => sum + r.total_amount, 0);
  return (
    <>
      <div className="mb-2 text-slate-500">
        {rows.length} đơn · tổng {formatVnd(total)}
      </div>
      <Table>
        <thead>
          <tr>
            <Th>Ngày đặt</Th>
            <Th>Mã đơn</Th>
            <Th>Khách hàng</Th>
            <Th>Trạng thái</Th>
            <Th numeric>Tổng tiền</Th>
          </tr>
        </thead>
        <tbody>
          {rows.map((o) => (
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
                <Link
                  className="text-brand-600 hover:underline"
                  href={`/customers/${o.customer_id}`}
                >
                  {o.customer_name ?? shortId(o.customer_id)}
                </Link>
              </Td>
              <Td>
                <StatusBadge status={o.status} />
              </Td>
              <Td numeric>{formatVnd(o.total_amount)}</Td>
            </tr>
          ))}
          {rows.length === 0 && (
            <EmptyRow colSpan={5}>Không có đơn phù hợp</EmptyRow>
          )}
        </tbody>
      </Table>
    </>
  );
}
