import { type ReactNode, Suspense } from "react";

import { AdminGate } from "@/features/admin/components/admin-gate";
import { AdminSideNav } from "@/features/admin/components/admin-side-nav";
import { Page } from "@/shared/ui/page";
import { PageHeaderSkeleton, SectionSkeleton } from "@/shared/ui/skeleton";

/**
 * A administração do site, só para o superadmin (para os outros, o "não
 * encontrado" de sempre): o menu lateral dela (Feedback, Comunidades, Contas
 * e Scanners) e a página larga. Enquanto a sessão carrega, só o esqueleto da
 * página, sem o menu, que diria que a área existe.
 */
// As props tipadas à mão, como na conta: o `LayoutProps` desta rota só existe
// depois que o Next regenera os tipos.
export default function AdminLayout({ children }: { children: ReactNode }) {
  return (
    <Suspense
      fallback={
        <Page width="wide">
          <PageHeaderSkeleton breadcrumb={false} />
          <SectionSkeleton rows={4} />
        </Page>
      }
    >
      <AdminGate>
        <AdminSideNav />
        <Page width="wide">{children}</Page>
      </AdminGate>
    </Suspense>
  );
}
