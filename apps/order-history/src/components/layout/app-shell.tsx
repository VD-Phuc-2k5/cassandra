'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { Button } from '@/components/ui';
import type { User } from '@/lib/api';
import { cn } from '@/lib/cn';
import { sessionStore } from '@/lib/session';
import { DbStatus } from './db-status';
import { isActive, visibleNav } from './nav';

export function AppShell({
  user,
  children,
}: {
  user: User;
  children: React.ReactNode;
}) {
  const pathname = usePathname();

  return (
    <div className="grid min-h-screen md:grid-cols-[232px_1fr]">
      <aside className="flex flex-col bg-sidebar px-3 py-4 text-slate-200 md:sticky md:top-0 md:h-screen">
        <div className="mb-3 flex items-center gap-2.5 border-b border-sidebar-line px-2 pb-4">
          <span className="grid size-9 place-items-center rounded-lg bg-brand-600 font-bold text-white">
            OH
          </span>
          <div>
            <div className="font-semibold">Order History</div>
            <div className="text-xs text-slate-400">Apache Cassandra demo</div>
          </div>
        </div>

        <nav aria-label="Điều hướng chính" className="flex flex-col gap-0.5">
          {visibleNav(user.role).map((item) => {
            const active = isActive(item.href, pathname);
            return (
              <Link
                key={item.href}
                href={item.href}
                aria-current={active ? 'page' : undefined}
                className={cn(
                  'rounded-md px-3 py-2',
                  active
                    ? 'bg-brand-600 text-white'
                    : 'text-slate-300 hover:bg-sidebar-hover',
                )}
              >
                {item.label}
              </Link>
            );
          })}
        </nav>

        <div className="mt-auto flex flex-col gap-2 border-t border-sidebar-line px-2 pt-3 text-xs">
          <DbStatus />
          <div>
            {user.full_name ?? user.username}{' '}
            <span className="ml-1 rounded bg-sidebar-line px-1.5 py-0.5">
              {user.role}
            </span>
          </div>
          <Button
            variant="ghost"
            size="sm"
            className="border-sidebar-line bg-transparent text-slate-200 hover:bg-sidebar-hover"
            onClick={() => sessionStore.clear()}
          >
            Đăng xuất
          </Button>
        </div>
      </aside>

      <main className="w-full max-w-7xl px-4 py-6 md:px-7">{children}</main>
    </div>
  );
}
