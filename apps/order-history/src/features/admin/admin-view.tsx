'use client';

import { Feedback, Grid2, PageHeader } from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { ClusterPanel } from './cluster-panel';
import { CsvExportPanel } from './csv-export-panel';
import { CsvImportPanel } from './csv-import-panel';
import { ResyncPanel } from './resync-panel';

export function AdminView() {
  // Một kênh thông báo chung cho các thao tác nhanh trên trang.
  const action = useAction();
  return (
    <>
      <PageHeader
        title="Quản trị dữ liệu"
        description="Thông tin cụm, kiểm tra số dòng, export/import CSV, đồng bộ lại bảng nhân bản"
      />
      <Feedback error={action.error} success={action.success} />
      <ClusterPanel />
      <Grid2>
        <CsvExportPanel action={action} />
        <CsvImportPanel />
      </Grid2>
      <ResyncPanel action={action} />
    </>
  );
}
