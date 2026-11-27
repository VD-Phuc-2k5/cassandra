import { StatusBadge } from '@/components/ui';
import type { HistoryEvent } from '@/lib/api';
import { formatDateTime } from '@/lib/format';

export function StatusTimeline({ events }: { events: HistoryEvent[] }) {
  return (
    <ol className="m-0 list-none p-0">
      {events.map((e) => (
        <li
          key={e.event_id}
          className="relative ml-1.5 border-l-2 border-slate-200 pb-3.5 pl-5 last:border-transparent before:absolute before:top-0.5 before:-left-[7px] before:size-3 before:rounded-full before:bg-brand-600"
        >
          <div>
            {e.old_status ? (
              <StatusBadge status={e.old_status} />
            ) : (
              <span className="text-slate-500">(tạo đơn)</span>
            )}{' '}
            → <StatusBadge status={e.new_status} />
          </div>
          <div className="text-slate-500">
            {formatDateTime(e.changed_at)} · bởi <b>{e.changed_by ?? '—'}</b>
            {e.note ? ` · ${e.note}` : ''}
          </div>
          <div className="font-mono text-xs text-slate-400">
            event_id (timeuuid): {e.event_id}
          </div>
        </li>
      ))}
    </ol>
  );
}
