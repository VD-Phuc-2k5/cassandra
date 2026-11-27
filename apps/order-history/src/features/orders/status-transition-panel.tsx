'use client';

import { useState } from 'react';
import { Button, CqlHint, Field, Input, Panel } from '@/components/ui';
import type { OrderStatus } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { STATUS_LABEL } from '@/lib/domain/order-status';

/** Chỉ hiện các nút chuyển trạng thái mà backend cho phép (`allowed_next_statuses`). */
export function StatusTransitionPanel({
  current,
  allowed,
  busy,
  onChange,
}: {
  current: OrderStatus;
  allowed: OrderStatus[];
  busy: boolean;
  onChange: (
    next: OrderStatus,
    note: string,
    label: string,
  ) => Promise<boolean>;
}) {
  const [note, setNote] = useState('');

  return (
    <Panel title="Cập nhật trạng thái">
      {allowed.length === 0 ? (
        <p className="text-slate-500">Đơn đã ở trạng thái kết thúc.</p>
      ) : (
        <>
          <Field label="Ghi chú cho lần chuyển trạng thái">
            <Input
              value={note}
              onChange={(e) => setNote(e.target.value)}
              placeholder="vd: Đã gọi xác nhận"
            />
          </Field>
          <div className="mt-3 flex flex-wrap gap-2">
            {allowed.map((next) => (
              <Button
                key={next}
                variant={next === 'CANCELLED' ? 'danger' : 'primary'}
                disabled={busy}
                onClick={async () => {
                  const ok = await onChange(
                    next,
                    note,
                    `Đã chuyển sang ${STATUS_LABEL[next]}`,
                  );
                  if (ok) setNote('');
                }}
              >
                → {STATUS_LABEL[next]}
              </Button>
            ))}
          </div>
        </>
      )}
      <CqlHint>{CQL.orderStatusChange(current)}</CqlHint>
    </Panel>
  );
}
