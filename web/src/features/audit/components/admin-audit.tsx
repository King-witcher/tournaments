import type { AuditQuery } from "../lib/audit-query";
import { getAuditPage } from "../server";
import { AuditLog } from "./audit-log";

/**
 * A Auditoria da administração: o registro do site inteiro, com a comunidade
 * de cada evento e, nos de conta, o IP e o aparelho no detalhe; os filtros de
 * comunidade, ação e período, e os links da tabela filtram pela pessoa, pela
 * comunidade e pelo torneio. Fica em `<Suspense>`.
 */
export async function AdminAudit({ query }: { query: AuditQuery }) {
  const source = { scope: "admin" } as const;
  const loaded = await getAuditPage(source, query);
  return (
    <AuditLog
      source={source}
      base="/admin/audit"
      query={query}
      loaded={loaded}
    />
  );
}
