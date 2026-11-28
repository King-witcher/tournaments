import { getTranslations } from "next-intl/server";
import { Fragment } from "react";

import { getMyTenants } from "@/features/tenants/server";
import { getMyTournaments } from "@/features/tournaments/server";
import { serverApi } from "@/shared/api/server";
import { TaskNoticeList } from "@/shared/ui/task-notice-list";
import { pendingNotices } from "../lib/pending-notices";

/**
 * O topo da home: o que só anda se quem vê agir, em todas as comunidades
 * (`pendingNotices`: as exceções primeiro e, dentro de cada grupo, o que ele
 * tem de fazer como jogador e depois o que espera a organização). Nada
 * esperando, nada aparece: o aviso com som e o push já chamam quando chega
 * algo, e a home recarrega sozinha pelo canal da pessoa. As mesmas
 * pendências ficam no topo do sininho, em qualquer página. Fica em
 * `<Suspense>`.
 *
 * `focusAfter`: o alvo do foco quando o check-in feito aqui some da lista.
 * `tenant`: só o desta comunidade (o início dela). Os avisos não dizem o
 * torneio nem a comunidade: quem vê descobre ao abrir.
 */
export async function WaitingForYou({
  focusAfter,
  tenant,
}: {
  focusAfter: string;
  tenant?: string;
}) {
  const [tenants, mine] = await Promise.all([
    getMyTenants(),
    getMyTournaments(),
  ]);
  if (!tenants) return null;
  // Só quem organiza pergunta à API: quem só joga receberia as listas vazias.
  const api = await serverApi();
  const organizing = tenants.some(
    (item) =>
      (tenant === undefined || item.slug === tenant) && item.role !== "player",
  )
    ? await api
        .GET("/me/organizing")
        .then(({ data }) => data)
        .catch(() => undefined)
    : undefined;

  const notices = pendingNotices({ mine, organizing, tenant, focusAfter });
  if (notices.length === 0) return null;
  const t = await getTranslations("Home.waiting");

  return (
    <TaskNoticeList label={t("title")}>
      {notices.map(({ key, node }) => (
        <Fragment key={key}>{node}</Fragment>
      ))}
    </TaskNoticeList>
  );
}
