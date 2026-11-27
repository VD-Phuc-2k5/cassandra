import { cn } from '@/lib/cn';

type Tone = 'error' | 'info' | 'success';

const TONE: Record<Tone, string> = {
  error: 'border-red-200 bg-red-50 text-red-800',
  info: 'border-blue-200 bg-blue-50 text-blue-900',
  success: 'border-emerald-200 bg-emerald-50 text-emerald-800',
};

export function Alert({
  tone,
  children,
}: {
  tone: Tone;
  children: React.ReactNode;
}) {
  return (
    <div
      role={tone === 'error' ? 'alert' : 'status'}
      className={cn('my-2 rounded-md border px-3 py-2', TONE[tone])}
    >
      {children}
    </div>
  );
}

/** Hiển thị thông báo lỗi/thành công nếu có — dùng chung với `useAction`, `useAsync`. */
export function Feedback({
  error,
  success,
}: {
  error?: string | null;
  success?: string | null;
}) {
  return (
    <>
      {error && <Alert tone="error">{error}</Alert>}
      {success && <Alert tone="success">{success}</Alert>}
    </>
  );
}
