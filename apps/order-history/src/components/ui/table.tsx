import type { TdHTMLAttributes, ThHTMLAttributes } from 'react';
import { cn } from '@/lib/cn';

export function Table({ children }: { children: React.ReactNode }) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full border-collapse text-left">{children}</table>
    </div>
  );
}

export function Th({
  numeric,
  className,
  ...props
}: { numeric?: boolean } & ThHTMLAttributes<HTMLTableCellElement>) {
  return (
    <th
      className={cn(
        'border-b border-slate-200 bg-slate-50 px-2.5 py-2 text-xs font-semibold tracking-wide text-slate-500 uppercase',
        numeric && 'text-right',
        className,
      )}
      {...props}
    />
  );
}

export function Td({
  numeric,
  mono,
  className,
  ...props
}: {
  numeric?: boolean;
  mono?: boolean;
} & TdHTMLAttributes<HTMLTableCellElement>) {
  return (
    <td
      className={cn(
        'border-b border-slate-200 px-2.5 py-2 align-top',
        numeric && 'text-right tabular-nums',
        mono && 'font-mono text-xs',
        className,
      )}
      {...props}
    />
  );
}

export function EmptyRow({
  colSpan,
  children,
}: {
  colSpan: number;
  children: React.ReactNode;
}) {
  return (
    <tr>
      <Td colSpan={colSpan} className="text-slate-500">
        {children}
      </Td>
    </tr>
  );
}
