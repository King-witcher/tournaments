import { useTranslations } from "next-intl";

import { EmptyState } from "@/shared/ui/empty-state";
import { PageHeader } from "@/shared/ui/page-header";
import { NewVetoRoomLink } from "./new-veto-room-link";

/** A sala venceu ou não existe, com o caminho para criar outra. */
export function VetoRoomGone() {
  const t = useTranslations("VetoRoom");
  return (
    <>
      <PageHeader title={t("title")} />
      <EmptyState
        action={<NewVetoRoomLink>{t("gone.create")}</NewVetoRoomLink>}
      >
        {t("gone.text")}
      </EmptyState>
    </>
  );
}
