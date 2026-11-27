'use client';

import { useState } from 'react';
import { Alert, Button, CqlHint, Feedback, Panel } from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { api, type ImportReport } from '@/lib/api';
import { CQL } from '@/lib/cql';

export function CsvImportPanel() {
  const [file, setFile] = useState<File | null>(null);
  const [report, setReport] = useState<ImportReport | null>(null);
  const { busy, error, run } = useAction();

  async function upload() {
    if (!file) return;
    setReport((await run(() => api.admin.importCustomers(file))) ?? null);
  }

  return (
    <Panel title="Import khách hàng (CSV)">
      <p className="text-slate-500">
        Cột bắt buộc: <code>full_name, email</code>; tùy chọn:{' '}
        <code>customer_id, phone, address, city</code>.
      </p>
      <div className="my-3 flex flex-wrap items-center gap-2.5">
        <input
          type="file"
          accept=".csv,text/csv"
          aria-label="Chọn file CSV"
          onChange={(e) => setFile(e.target.files?.[0] ?? null)}
        />
        <Button disabled={!file || busy} onClick={upload}>
          {busy ? 'Đang nhập…' : 'Import'}
        </Button>
      </div>
      <Feedback error={error} />
      {report && <ImportSummary report={report} />}
      <CqlHint>{CQL.importCustomers}</CqlHint>
    </Panel>
  );
}

function ImportSummary({ report }: { report: ImportReport }) {
  return (
    <Alert tone={report.errors.length ? 'info' : 'success'}>
      Tổng {report.total_rows} dòng · thành công <b>{report.imported}</b> · lỗi{' '}
      <b>{report.errors.length}</b>
      {report.errors.length > 0 && (
        <ul className="mt-1 list-disc pl-5">
          {report.errors.map((er) => (
            <li key={er.line}>
              Dòng {er.line} ({er.email}): {er.reason}
            </li>
          ))}
        </ul>
      )}
    </Alert>
  );
}
