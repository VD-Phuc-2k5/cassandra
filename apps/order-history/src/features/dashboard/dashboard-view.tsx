'use client';

import { useCallback, useState } from 'react';
import {
  CqlHint,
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
} from '@/components/ui';
import { useAsync } from '@/hooks/use-async';
import { api, type DailyStats } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { todayVN } from '@/lib/date';
import { ORDER_STATUSES, STATUS_LABEL } from '@/lib/domain/order-status';
import { formatVnd } from '@/lib/format';
import { countOf, summarize, type DashboardSummary } from './summary';

const RANGE_OPTIONS = [7, 14, 31] as const;

export function DashboardView() {
  const [day, setDay] = useState(() => todayVN());
  const [days, setDays] = useState<number>(7);
  const loader = useCallback(
    () => api.orders.dashboard(day, days),
    [day, days],
  );
  const { data: stats, error } = useAsync(loader);

  return (
    <>
      <PageHeader
        title="Tổng quan"
        description="Số đơn theo ngày tạo đơn và trạng thái hiện tại"
        actions={
          <>
            <Field label="Đến ngày">
              <Input
                type="date"
                value={day}
                onChange={(e) => setDay(e.target.value)}
              />
            </Field>
            <Field label="Số ngày">
              <Select
                value={days}
                onChange={(e) => setDays(Number(e.target.value))}
              >
                {RANGE_OPTIONS.map((n) => (
                  <option key={n} value={n}>
                    {n} ngày
                  </option>
                ))}
              </Select>
            </Field>
          </>
        }
      />
      <CqlHint>{CQL.dashboard(days)}</CqlHint>
      <Feedback error={error} />
      {stats && (
        <DashboardBody stats={stats} summary={summarize(stats)} days={days} />
      )}
    </>
  );
}

function DashboardBody({
  stats,
  summary,
  days,
}: {
  stats: DailyStats[];
  summary: DashboardSummary;
  days: number;
}) {
  const lastDay = summary.lastDay?.day ?? '';
  return (
    <>
      <div className="mb-4 grid grid-cols-[repeat(auto-fit,minmax(170px,1fr))] gap-3">
        <Kpi label={`Đơn trong ${days} ngày`} value={summary.totalOrders} />
        <Kpi
          label="Doanh thu ghi nhận*"
          value={formatVnd(summary.totalRevenue)}
        />
        <Kpi
          label={`Đơn ngày ${lastDay}`}
          value={summary.lastDay?.total_orders ?? 0}
        />
        <Kpi
          label={`Chờ xác nhận (${lastDay})`}
          value={countOf(summary.lastDay, 'PENDING')}
        />
      </div>

      <Panel title="Số đơn theo ngày">
        <DailyBars stats={stats} max={summary.maxDailyOrders} />
      </Panel>

      <Panel title="Chi tiết theo trạng thái">
        <Table>
          <thead>
            <tr>
              <Th>Ngày</Th>
              {ORDER_STATUSES.map((s) => (
                <Th key={s} numeric title={s}>
                  {STATUS_LABEL[s]}
                </Th>
              ))}
              <Th numeric>Tổng đơn</Th>
              <Th numeric>Doanh thu*</Th>
            </tr>
          </thead>
          <tbody>
            {[...stats].reverse().map((d) => (
              <tr key={d.day}>
                <Td>{d.day}</Td>
                {ORDER_STATUSES.map((s) => (
                  <Td key={s} numeric>
                    {countOf(d, s) || ''}
                  </Td>
                ))}
                <Td numeric className="font-semibold">
                  {d.total_orders}
                </Td>
                <Td numeric>{formatVnd(d.total_revenue)}</Td>
              </tr>
            ))}
          </tbody>
        </Table>
        <p className="mt-2 text-slate-500">
          * Doanh thu ghi nhận không tính đơn <StatusBadge status="CANCELLED" />{' '}
          và <StatusBadge status="RETURNED" />.
        </p>
      </Panel>
    </>
  );
}

function Kpi({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="rounded-lg border border-slate-200 bg-white px-4 py-3">
      <div className="text-slate-500">{label}</div>
      <div className="mt-1 text-xl font-semibold">{value}</div>
    </div>
  );
}

const BAR_MAX_PX = 130;

function DailyBars({ stats, max }: { stats: DailyStats[]; max: number }) {
  return (
    <div
      className="flex h-44 items-end gap-2.5 pt-2.5"
      role="img"
      aria-label="Biểu đồ số đơn theo ngày"
    >
      {stats.map((d) => (
        <div
          key={d.day}
          className="flex flex-1 flex-col items-center gap-1 text-xs text-slate-500"
        >
          <span>{d.total_orders}</span>
          <div
            className="min-h-0.5 w-full max-w-12 rounded-t bg-brand-600"
            style={{ height: `${(d.total_orders / max) * BAR_MAX_PX}px` }}
          />
          <span>{d.day.slice(5)}</span>
        </div>
      ))}
    </div>
  );
}
