'use client';

import { useCallback } from 'react';
import { useAsync } from '@/hooks/use-async';
import { api } from '@/lib/api';
import { cn } from '@/lib/cn';

/** Đèn trạng thái kết nối Cassandra (gọi `/api/health`). */
export function DbStatus() {
  const loader = useCallback(() => api.system.health(), []);
  const { data, error, loading } = useAsync(loader);
  const up = data?.status === 'UP';
  const label = loading
    ? 'Đang kiểm tra DB…'
    : up
      ? `Cassandra ${data?.cassandra_version ?? ''}`
      : 'Mất kết nối DB';

  return (
    <div
      title={error ?? data?.error ?? undefined}
      className={cn(
        loading ? 'text-slate-400' : up ? 'text-emerald-300' : 'text-red-300',
      )}
    >
      ● {label}
    </div>
  );
}
