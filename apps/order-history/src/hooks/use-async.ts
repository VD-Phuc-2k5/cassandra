'use client';

import { useCallback, useEffect, useState } from 'react';
import { errorMessage } from '@/lib/api';

export interface AsyncState<T> {
  data: T | null;
  error: string | null;
  loading: boolean;
  /** Tải lại với cùng tham số (sau khi ghi dữ liệu, hoặc khi gặp xung đột). */
  reload: () => void;
  /** Thay dữ liệu bằng kết quả mới mà API ghi trả về — khỏi gọi lại server. */
  setData: (data: T) => void;
}

/**
 * Tải dữ liệu bất đồng bộ cho component.
 *
 * `loader` phải được bọc `useCallback` với đúng dependency (lint kiểm tra được):
 * mỗi khi loader đổi (ví dụ đổi bộ lọc) thì tải lại; kết quả của request cũ
 * về muộn sẽ bị bỏ qua, tránh hiển thị dữ liệu của bộ lọc trước.
 */
export function useAsync<T>(loader: () => Promise<T>): AsyncState<T> {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let active = true;
    setLoading(true);
    loader()
      .then((result) => {
        if (!active) return;
        setData(result);
        setError(null);
      })
      .catch((e: unknown) => {
        if (active) setError(errorMessage(e));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [loader, version]);

  const reload = useCallback(() => setVersion((v) => v + 1), []);

  return { data, error, loading, reload, setData };
}
