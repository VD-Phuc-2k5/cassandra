'use client';

import { useCallback, useState } from 'react';
import {
  Button,
  CqlHint,
  Feedback,
  Grid2,
  KeyValueList,
  Panel,
  Table,
  Td,
  Th,
} from '@/components/ui';
import { useAsync } from '@/hooks/use-async';
import { api, errorMessage, type ClusterInfo } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { orDash } from '@/lib/format';

export function ClusterPanel() {
  const loader = useCallback(() => api.admin.cluster(), []);
  const { data: info, error } = useAsync(loader);

  if (!info) return <Feedback error={error} />;
  return (
    <Grid2>
      <Panel title="Cụm Cassandra">
        <ClusterSummary info={info} />
        <CqlHint>{CQL.cluster}</CqlHint>
      </Panel>
      <Panel title="Bảng trong keyspace">
        <TableCounts
          tables={info.tables.map((t) => [t.table_name, t.comment ?? ''])}
        />
      </Panel>
    </Grid2>
  );
}

function ClusterSummary({ info }: { info: ClusterInfo }) {
  const local = info.local;
  return (
    <KeyValueList
      items={[
        ['Cluster', orDash(local?.cluster_name)],
        ['Phiên bản', orDash(local?.release_version)],
        [
          'Data center / rack',
          `${orDash(local?.data_center)} / ${orDash(local?.rack)}`,
        ],
        ['Số node', info.node_count],
        ['Partitioner', <code key="p">{orDash(local?.partitioner)}</code>],
        ['CQL', orDash(local?.cql_version)],
        ['Keyspace', <code key="k">{info.keyspace}</code>],
        [
          'Replication',
          <code key="r">{JSON.stringify(info.replication)}</code>,
        ],
        ['Consistency (app)', <code key="c">{info.app_consistency}</code>],
      ]}
    />
  );
}

type CountCell = number | 'loading' | { error: string };

/** Đếm lần lượt từng bảng (COUNT(*) là full scan — không chạy song song cho đỡ tải cụm). */
function TableCounts({
  tables,
}: {
  tables: Array<[name: string, comment: string]>;
}) {
  const [counts, setCounts] = useState<Record<string, CountCell>>({});
  const [running, setRunning] = useState(false);

  async function countAll() {
    setRunning(true);
    for (const [name] of tables) {
      setCounts((c) => ({ ...c, [name]: 'loading' }));
      try {
        const res = await api.admin.countRows(name);
        setCounts((c) => ({ ...c, [name]: res.row_count }));
      } catch (e) {
        setCounts((c) => ({ ...c, [name]: { error: errorMessage(e) } }));
      }
    }
    setRunning(false);
  }

  return (
    <>
      <Table>
        <thead>
          <tr>
            <Th>Bảng</Th>
            <Th>Mục đích (comment)</Th>
            <Th numeric>Số dòng</Th>
          </tr>
        </thead>
        <tbody>
          {tables.map(([name, comment]) => (
            <tr key={name}>
              <Td mono>{name}</Td>
              <Td className="text-slate-500">{comment}</Td>
              <Td numeric>{renderCount(counts[name])}</Td>
            </tr>
          ))}
        </tbody>
      </Table>
      <Button
        variant="ghost"
        size="sm"
        className="mt-2"
        disabled={running}
        onClick={countAll}
      >
        Đếm số dòng (COUNT(*) — full scan)
      </Button>
    </>
  );
}

function renderCount(cell: CountCell | undefined): React.ReactNode {
  if (cell === undefined) return '';
  if (cell === 'loading') return '…';
  if (typeof cell === 'number') return cell.toLocaleString('vi-VN');
  return (
    <span className="text-red-700" title={cell.error}>
      lỗi
    </span>
  );
}
