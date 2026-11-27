import type { OrderStatus } from '@/lib/api';
import { cn } from '@/lib/cn';
import { STATUS_LABEL, STATUS_TONE } from '@/lib/domain/order-status';

export function StatusBadge({ status }: { status?: OrderStatus | null }) {
  if (!status) return <span className="text-slate-400">—</span>;
  return (
    <span
      title={status}
      className={cn(
        'inline-block rounded-full px-2 py-0.5 text-xs font-semibold whitespace-nowrap',
        STATUS_TONE[status],
      )}
    >
      {STATUS_LABEL[status]}
    </span>
  );
}
