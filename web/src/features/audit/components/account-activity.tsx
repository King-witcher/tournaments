import type { AuditQuery } from "../lib/audit-query";
import { getAuditPage } from "../server";
import { AuditLog } from "./audit-log";

/**
 * A Atividade da conta: as entradas (por qual método, de que aparelho e IP),
 * a senha, o email, os logins e a exclusão, com o filtro por período. É onde
 * a pessoa vê que alguém entrou na conta dela. Fica em `<Suspense>`.
 */
export async function AccountActivity({ query }: { query: AuditQuery }) {
  const source = { scope: "account" } as const;
  const loaded = await getAuditPage(source, query);
  return (
    <AuditLog
      source={source}
      base="/account/activity"
      query={query}
      loaded={loaded}
    />
  );
}
