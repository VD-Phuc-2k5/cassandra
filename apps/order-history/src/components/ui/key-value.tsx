/** Danh sách "nhãn: giá trị" (thẻ <dl>). */
export function KeyValueList({
  items,
}: {
  items: Array<[label: string, value: React.ReactNode]>;
}) {
  return (
    <dl className="grid grid-cols-[150px_1fr] gap-x-3 gap-y-1.5">
      {items.map(([label, value]) => (
        <div key={label} className="contents">
          <dt className="text-slate-500">{label}</dt>
          <dd className="min-w-0 break-words">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
