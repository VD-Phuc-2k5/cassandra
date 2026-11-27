'use client';

import { useState } from 'react';
import { Button, Field, Input, Panel, Toolbar } from '@/components/ui';
import type { ActionState } from '@/hooks/use-action';
import { api } from '@/lib/api';
import { isUuid } from '@/lib/validation';

export function ResyncPanel({ action }: { action: ActionState }) {
  const [orderId, setOrderId] = useState('');
  const id = orderId.trim();

  return (
    <Panel title="Đồng bộ lại bảng nhân bản của 1 đơn">
      <p className="text-slate-500">
        Dùng khi pha 2 của thao tác đổi trạng thái thất bại: dựng lại
        orders_by_customer và orders_by_status_day từ bản ghi gốc orders_by_id.
      </p>
      <Toolbar
        className="mt-3"
        onSubmit={async (e) => {
          e.preventDefault();
          await action.run(
            () => api.admin.resyncOrder(id),
            (res) =>
              `Đã đồng bộ (logged batch gồm ${res.statements_in_batch} câu lệnh)`,
          );
        }}
      >
        <Field label="Mã đơn (UUID)" className="flex-1">
          <Input value={orderId} onChange={(e) => setOrderId(e.target.value)} />
        </Field>
        <Button type="submit" disabled={action.busy || !isUuid(id)}>
          Đồng bộ lại
        </Button>
      </Toolbar>
    </Panel>
  );
}
