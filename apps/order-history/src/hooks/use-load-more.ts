'use client';

import { useCallback, useEffect, useState } from 'react';
import { errorMessage, type Page } from '@/lib/api';

/**
 * Danh sách "Tải thêm": trang đầu tải lại khi `fetchPage` đổi (đổi bộ lọc),
 * các trang sau được NỐI vào cuối.
 */
export function useLoadMore<T>(
  fetchPage: (token: string | null) => Promise<Page<T>>,
) {
  const [items, setItems] = useState<T[]>([]);
  const [next, setNext] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let active = true;
    setLoading(true);
    fetchPage(null)
      .then((page) => {
        if (!active) return;
        setItems(page.items);
        setNext(page.next_page_token ?? null);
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
  }, [fetchPage]);

  const loadMore = useCallback(async () => {
    if (!next) return;
    setLoading(true);
    try {
      const page = await fetchPage(next);
      setItems((prev) => [...prev, ...page.items]);
      setNext(page.next_page_token ?? null);
      setError(null);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setLoading(false);
    }
  }, [fetchPage, next]);

  return { items, error, loading, hasMore: next !== null, loadMore };
}
