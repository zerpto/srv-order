import { useCallback, useEffect, useRef, useState } from "react";
import type { ApiError } from "./result";
import type { ListParams, Order, OrderKind } from "./types";
import { useClient } from "./use-client";

const PER_PAGE = 25;

type Loaded = {
  /** What was asked, so an answer to an older question is never shown. */
  id: string;
  rows: Order[];
  page: number;
  totalPages: number;
  totalItems: number;
  error: ApiError | null;
};

type Filters = Omit<ListParams, "page" | "perPage">;

/**
 * The orders of `kind` for the filters, one page at a time ("load more"): `rows` is every loaded
 * page. Shaped as `TableList` for `DataTable`. Reloads from page 1 when a filter changes or after
 * `refetch`.
 */
export function useOrderList(kind: OrderKind, filters: Filters) {
  const client = useClient();
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const { status, partyId, sort, from, to } = filters;
  const id = [kind, status, partyId, sort, from, to, attempt].join("|");
  const currentId = useRef(id);
  currentId.current = id;

  useEffect(() => {
    const controller = new AbortController();
    client
      .list(
        kind,
        { status, partyId, sort, from, to, page: 1, perPage: PER_PAGE },
        controller.signal,
      )
      .then((result) => {
        if (controller.signal.aborted) return;
        setLoadingMore(false);
        setLoaded(
          result.ok
            ? {
                id,
                rows: result.data.data,
                page: 1,
                totalPages: result.data.meta.pagination.total_pages,
                totalItems: result.data.meta.pagination.total_items,
                error: null,
              }
            : { id, rows: [], page: 1, totalPages: 1, totalItems: 0, error: result },
        );
      });
    return () => controller.abort();
  }, [client, kind, status, partyId, sort, from, to, id]);

  const current = loaded?.id === id ? loaded : null;
  const hasNextPage =
    current !== null && current.error === null && current.page < current.totalPages;

  const fetchNextPage = useCallback(async () => {
    if (!current || loadingMore) return;
    setLoadingMore(true);
    const result = await client.list(kind, {
      status,
      partyId,
      sort,
      from,
      to,
      page: current.page + 1,
      perPage: PER_PAGE,
    });
    // The filter changed meanwhile: this page belongs to another list.
    if (currentId.current !== id) return;
    setLoadingMore(false);
    if (!result.ok) return;
    const known = new Set(current.rows.map((row) => row.id));
    setLoaded({
      ...current,
      rows: [...current.rows, ...result.data.data.filter((row) => !known.has(row.id))],
      page: current.page + 1,
      totalPages: result.data.meta.pagination.total_pages,
    });
  }, [client, current, from, id, kind, loadingMore, partyId, sort, status, to]);

  return {
    rows: current?.rows ?? [],
    isPending: current === null,
    isError: current?.error != null,
    error: current?.error ?? null,
    totalItems: current?.totalItems ?? 0,
    refetch: () => setAttempt((count) => count + 1),
    hasNextPage,
    isFetchingNextPage: loadingMore,
    fetchNextPage,
  };
}
