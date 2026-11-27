/** Chú thích kỹ thuật: thao tác đang đọc/ghi bảng Cassandra nào (nội dung ở `lib/cql.ts`). */
export function CqlHint({ children }: { children: string }) {
  return (
    <pre className="my-3 overflow-x-auto border-l-4 border-slate-300 bg-slate-100 px-3 py-2 font-mono text-xs whitespace-pre-wrap text-slate-600">
      {children}
    </pre>
  );
}
