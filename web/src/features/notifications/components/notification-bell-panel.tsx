"use client";

import { Notification as BellIcon } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useId, useRef } from "react";

import { HeaderPanelAction } from "@/shared/ui/header-panel-action";
import { useBellCount } from "../hooks/use-bell-count";
import type { NotificationLists } from "../hooks/use-notification-lists";
import { usePendingNotices } from "../hooks/use-pending-notices";
import { NotificationList } from "./notification-list";

/**
 * O sininho: ação do cabeçalho com o número do que espera quem vê, no
 * indicador do Carbon: as pendências, que só saem com a ação feita, e as
 * notificações que faltam ler (da conexão da aba, que soma cada aviso), o
 * mesmo assunto contado uma vez (`useBellCount`). Ao abrir, as pendências no
 * topo e as listas de notificações, inclusive o que já saiu da tela. Abrir não
 * marca nada. As últimas listas que chegaram ficam aqui, para a abertura
 * seguinte não começar vazia.
 */
export function NotificationBellPanel() {
  const t = useTranslations("Notifications.bell");
  const titleId = `${useId()}-title`;
  const pending = usePendingNotices(titleId);
  const count = useBellCount(pending);
  const saved = useRef<NotificationLists>({});
  return (
    <HeaderPanelAction
      label={t("label")}
      icon={<BellIcon size={20} />}
      badgeCount={count}
    >
      <NotificationList saved={saved} pending={pending} titleId={titleId} />
    </HeaderPanelAction>
  );
}
