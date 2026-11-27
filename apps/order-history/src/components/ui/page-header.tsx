export function PageHeader({
  title,
  description,
  breadcrumb,
  actions,
}: {
  title: React.ReactNode;
  description?: React.ReactNode;
  breadcrumb?: React.ReactNode;
  actions?: React.ReactNode;
}) {
  return (
    <header className="mb-5 flex flex-wrap items-end justify-between gap-3">
      <div className="min-w-0">
        {breadcrumb && (
          <div className="text-sm text-slate-500">{breadcrumb}</div>
        )}
        <h1 className="break-all">{title}</h1>
        {description && <div className="text-slate-500">{description}</div>}
      </div>
      {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
    </header>
  );
}
