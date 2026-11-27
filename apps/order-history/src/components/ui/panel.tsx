import { cn } from '@/lib/cn';

export function Panel({
  title,
  actions,
  className,
  children,
}: {
  title?: React.ReactNode;
  actions?: React.ReactNode;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <section
      className={cn(
        'mb-4 rounded-lg border border-slate-200 bg-white px-5 py-4',
        className,
      )}
    >
      {(title || actions) && (
        <div className="flex items-start justify-between gap-3">
          {title && <h2>{title}</h2>}
          {actions}
        </div>
      )}
      {children}
    </section>
  );
}

export function Grid2({ children }: { children: React.ReactNode }) {
  return <div className="grid gap-4 lg:grid-cols-2">{children}</div>;
}
