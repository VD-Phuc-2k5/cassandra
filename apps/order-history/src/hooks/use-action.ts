'use client';

import { useCallback, useState } from 'react';
import { errorMessage } from '@/lib/api';

export interface ActionState {
  busy: boolean;
  error: string | null;
  success: string | null;
  /**
   * Chạy một thao tác ghi; trả về kết quả, hoặc `undefined` nếu lỗi (lỗi đã nằm trong `error`).
   * Gom phần lặp lại ở mọi nút bấm: bật/tắt `busy`, xóa thông báo cũ, bắt lỗi.
   */
  run: <T>(
    action: () => Promise<T>,
    successMessage?: string | ((result: T) => string),
  ) => Promise<T | undefined>;
  clear: () => void;
}

export function useAction(): ActionState {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const run = useCallback(
    async <T>(
      action: () => Promise<T>,
      successMessage?: string | ((result: T) => string),
    ) => {
      setBusy(true);
      setError(null);
      setSuccess(null);
      try {
        const result = await action();
        if (successMessage) {
          setSuccess(
            typeof successMessage === 'function'
              ? successMessage(result)
              : successMessage,
          );
        }
        return result;
      } catch (e) {
        setError(errorMessage(e));
        return undefined;
      } finally {
        setBusy(false);
      }
    },
    [],
  );

  const clear = useCallback(() => {
    setError(null);
    setSuccess(null);
  }, []);

  return { busy, error, success, run, clear };
}
