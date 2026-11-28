import { getTranslations } from "next-intl/server";

import { ListItem, UnorderedList } from "@/shared/ui/carbon/list";
import { Stack } from "@/shared/ui/carbon/stack";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { DataExportButton } from "./data-export-button";

/** Os assuntos do arquivo, na ordem em que ele os traz. */
const CONTENTS = [
  "account",
  "security",
  "play",
  "uploads",
  "notifications",
] as const;

/**
 * A cópia dos dados, para quem não sabe o que é JSON: o que é o arquivo, o
 * que vem nele, como vão as imagens e o botão que o baixa. Só texto fixo: a
 * página não espera nada da API até o clique.
 */
export async function DataExportSection() {
  const t = await getTranslations("DataExport");
  return (
    <Panel>
      <Section title={t("heading")}>
        <Stack gap={5}>
          <p>{t("intro")}</p>
          <div>
            <p>{t("contentsLabel")}</p>
            {/* `isExpressive`: o corpo do `body-02`, igual aos parágrafos. */}
            <UnorderedList isExpressive>
              {CONTENTS.map((key) => (
                <ListItem key={key}>{t(`contents.${key}`)}</ListItem>
              ))}
            </UnorderedList>
          </div>
          <p>{t("images")}</p>
          <p>{t("others")}</p>
          <DataExportButton />
        </Stack>
      </Section>
    </Panel>
  );
}
