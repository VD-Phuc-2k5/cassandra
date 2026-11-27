'use client';

import { useCallback, useReducer } from 'react';
import type { Page } from '@/lib/api';
import {
  currentToken,
  cursorReducer,
  initialCursor,
  pageNumber,
} from './cursor';
import { useAsync } from './use-async';

/** Danh sách có nút "Trang trước / Trang sau" trên paging state của Cassandra. */
export function useCursorPager<T>(
  fetchPage: (token: string | null) => Promise<Page<T>>,
) {
  const [cursor, dispatch] = useReducer(cursorReducer, initialCursor);
  const token = currentToken(cursor);
  const loader = useCallback(() => fetchPage(token), [fetchPage, token]);
  const { data, error, loading, reload } = useAsync(loader);
  const nextToken = data?.next_page_token ?? null;

  return {
    items: data?.items ?? [],
    error,
    loading,
    reload,
    page: pageNumber(cursor),
    canPrev: cursor.tokens.length > 1,
    canNext: nextToken !== null,
    prev: () => dispatch({ type: 'back' }),
    next: () => {
      if (nextToken) dispatch({ type: 'forward', token: nextToken });
    },
  };
}
