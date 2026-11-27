import type {
  InputHTMLAttributes,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from 'react';
import { cn } from '@/lib/cn';

const control =
  'w-full min-w-0 rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-slate-800 ' +
  'focus:border-brand-500 focus:ring-2 focus:ring-brand-100 focus:outline-none';

/** Nhãn bọc quanh ô nhập => trình đọc màn hình gắn nhãn đúng ô, không cần `id`. */
export function Field({
  label,
  className,
  children,
}: {
  label: React.ReactNode;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <label
      className={cn('flex flex-col gap-1 text-xs text-slate-500', className)}
    >
      {label}
      {children}
    </label>
  );
}

export function Input({
  className,
  ...props
}: InputHTMLAttributes<HTMLInputElement>) {
  return <input className={cn(control, className)} {...props} />;
}

export function Select({
  className,
  ...props
}: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select className={cn(control, className)} {...props} />;
}

export function Textarea({
  className,
  ...props
}: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea className={cn(control, className)} {...props} />;
}

/** Hàng công cụ: các ô lọc + nút, tự xuống dòng trên màn hình hẹp. */
export function Toolbar({
  className,
  children,
  ...props
}: React.FormHTMLAttributes<HTMLFormElement>) {
  return (
    <form
      className={cn('mb-3 flex flex-wrap items-end gap-2.5', className)}
      {...props}
    >
      {children}
    </form>
  );
}
