'use client';

import { useState } from 'react';
import { Button, Feedback, Field, Input } from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import type { Customer, CustomerInput } from '@/lib/api';

type FormState = Required<{ [K in keyof CustomerInput]: string }>;

const toForm = (c?: Customer): FormState => ({
  full_name: c?.full_name ?? '',
  email: c?.email ?? '',
  phone: c?.phone ?? '',
  address: c?.address ?? '',
  city: c?.city ?? '',
});

export function CustomerForm({
  initial,
  submitLabel,
  onSubmit,
  onCancel,
}: {
  initial?: Customer;
  submitLabel: string;
  onSubmit: (input: CustomerInput) => Promise<unknown>;
  onCancel?: () => void;
}) {
  const [form, setForm] = useState<FormState>(() => toForm(initial));
  const { busy, error, run } = useAction();

  const bind = (key: keyof FormState) => ({
    value: form[key],
    onChange: (e: React.ChangeEvent<HTMLInputElement>) =>
      setForm((f) => ({ ...f, [key]: e.target.value })),
  });

  return (
    <form
      className="grid gap-3 md:grid-cols-2"
      onSubmit={(e) => {
        e.preventDefault();
        void run(() => onSubmit(form));
      }}
    >
      <Field label="Họ tên *">
        <Input {...bind('full_name')} required maxLength={100} />
      </Field>
      <Field label="Email *">
        <Input type="email" {...bind('email')} required />
      </Field>
      <Field label="Điện thoại">
        <Input {...bind('phone')} placeholder="0901234567" />
      </Field>
      <Field label="Tỉnh/Thành phố">
        <Input {...bind('city')} />
      </Field>
      <Field label="Địa chỉ" className="md:col-span-2">
        <Input {...bind('address')} />
      </Field>
      <div className="md:col-span-2">
        <Feedback error={error} />
        <div className="flex gap-2">
          <Button type="submit" disabled={busy}>
            {busy ? 'Đang lưu…' : submitLabel}
          </Button>
          {onCancel && (
            <Button variant="ghost" onClick={onCancel}>
              Hủy
            </Button>
          )}
        </div>
      </div>
    </form>
  );
}
