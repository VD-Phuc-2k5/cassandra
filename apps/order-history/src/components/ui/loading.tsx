export function Loading({ label = 'Đang tải…' }: { label?: string }) {
  return (
    <div
      role="status"
      className="grid min-h-[40vh] place-items-center text-slate-500"
    >
      {label}
    </div>
  );
}
