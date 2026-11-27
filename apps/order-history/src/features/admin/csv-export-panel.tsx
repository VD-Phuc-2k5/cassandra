'use client';

import { useState } from 'react';
import { Button, CqlHint, Field, Input, Panel } from '@/components/ui';
import type { ActionState } from '@/hooks/use-action';
import { api } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { todayVN } from '@/lib/date';
import { saveBlob } from '@/lib/download';

export function CsvExportPanel({ action }: { action: ActionState }) {
  const [day, setDay] = useState(() => todayVN());

  const download = (filename: string, fetchBlob: () => Promise<Blob>) =>
    action.run(
      async () => saveBlob(await fetchBlob(), filename),
      `Đã tải ${filename}`,
    );

  return (
    <Panel title="Export CSV">
      <div className="mb-3">
        <Button
          disabled={action.busy}
          onClick={() => download('customers.csv', api.admin.exportCustomers)}
        >
          Tải customers.csv
        </Button>
      </div>
      <div className="flex flex-wrap items-end gap-2.5">
        <Field label="Ngày tạo đơn">
          <Input
            type="date"
            value={day}
            onChange={(e) => setDay(e.target.value)}
          />
        </Field>
        <Button
          disabled={action.busy || !day}
          onClick={() =>
            download(`orders_${day}.csv`, () => api.admin.exportOrders(day))
          }
        >
          Tải orders_{day}.csv
        </Button>
      </div>
      <CqlHint>{CQL.exports}</CqlHint>
    </Panel>
  );
}
