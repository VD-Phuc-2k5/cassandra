import type { ButtonHTMLAttributes } from 'react';
import Link, { type LinkProps } from 'next/link';
import { cn } from '@/lib/cn';

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger';
type Size = 'sm' | 'md';

const VARIANT: Record<Variant, string> = {
  primary: 'bg-brand-600 text-white hover:bg-brand-700',
  secondary: 'bg-slate-200 text-slate-800 hover:bg-slate-300',
  ghost: 'border border-slate-300 bg-white text-slate-700 hover:bg-slate-100',
  danger: 'border border-red-200 bg-white text-red-700 hover:bg-red-50',
};

const SIZE: Record<Size, string> = {
  sm: 'px-2.5 py-1 text-xs',
  md: 'px-3.5 py-1.5 text-sm',
};

interface StyleProps {
  variant?: Variant;
  size?: Size;
}

const buttonClass = ({ variant = 'primary', size = 'md' }: StyleProps) =>
  cn(
    'inline-flex items-center justify-center gap-1 rounded-md font-medium whitespace-nowrap transition-colors',
    'disabled:cursor-not-allowed disabled:opacity-50',
    VARIANT[variant],
    SIZE[size],
  );

export function Button({
  variant,
  size,
  className,
  type = 'button',
  ...props
}: StyleProps & ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button
      type={type}
      className={cn(buttonClass({ variant, size }), className)}
      {...props}
    />
  );
}

/** Liên kết trông như nút (điều hướng thì dùng thẻ <a>, không dùng <button>). */
export function ButtonLink({
  variant,
  size,
  className,
  children,
  ...props
}: StyleProps & LinkProps & { className?: string; children: React.ReactNode }) {
  return (
    <Link className={cn(buttonClass({ variant, size }), className)} {...props}>
      {children}
    </Link>
  );
}
