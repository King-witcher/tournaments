import { getTranslations } from "next-intl/server";

import { NewVetoRoomLink } from "./new-veto-room-link";

/**
 * A entrada da sala de veto no início de quem entrou: uma ação do cabeçalho
 * (`PageHeader` `actions`), secundária, porque o início é das tarefas e dos
 * torneios. Leva à criação da sala.
 */
export async function VetoRoomEntry() {
  const t = await getTranslations("VetoRoom");
  return <NewVetoRoomLink kind="tertiary">{t("create")}</NewVetoRoomLink>;
}
