import { getLocale, getTranslations } from "next-intl/server";

import { rulesImagesOf } from "@/features/images/lib/rules-images";
import { getImageSettings } from "@/features/images/server";
import { loadMaps } from "@/features/matches/server";
import { Stack } from "@/shared/ui/carbon/stack";
import { MarkdownText } from "@/shared/ui/markdown-text";
import { PageColumns } from "@/shared/ui/page-columns";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { UserText } from "@/shared/ui/user-text";
import { localizedTexts, rulesSource } from "../lib/localize";
import { hasStarted, isFinished } from "../lib/status";
import { loadTournament } from "../server";
import { RulesEditor } from "./rules-editor";
import { TournamentAutoRules } from "./tournament-auto-rules";
import styles from "./tournament-rules.module.scss";
import { TournamentSetupSummary } from "./tournament-setup-summary";

type Props = { tenant: string; slug: string };

/**
 * A seção Regras, em duas colunas a partir do `lg`. Na principal, na largura
 * de leitura: depois do início, a descrição (que sai da Visão geral); "Como
 * funciona", o texto que sai da configuração do torneio; embaixo, as regras
 * que a organização escreve (em Markdown, `MarkdownText`), no idioma de quem
 * vê (sem tradução, o original). Na estreita, o resumo do formato da Visão
 * geral, para consultar de relance sem ler o texto todo. Para a organização,
 * até o torneio encerrar, a seção das regras da organização aparece sempre,
 * com "Editar" (ou o convite a escrever) ali mesmo; para os outros, só quando
 * há texto: sem ele, o automático basta. Fica em `<Suspense>`.
 */
export async function TournamentRules({ tenant, slug }: Props) {
  const [t, locale, loaded, maps, imageSettings] = await Promise.all([
    getTranslations("Tournament"),
    getLocale(),
    loadTournament(tenant, slug),
    loadMaps(),
    getImageSettings(),
  ]);
  if (loaded.kind !== "ok") return null;

  const { me, tournament } = loaded;
  const source = rulesSource(tournament, locale);
  const { description } = localizedTexts(tournament, locale);
  const editable = me.role !== "player" && !isFinished(tournament.status);
  const images = rulesImagesOf(imageSettings);
  return (
    <PageColumns
      main={
        // Texto corrido e o campo das regras na largura de leitura.
        <div className={styles.reading}>
          <Stack gap={7}>
            {hasStarted(tournament.status) && description && (
              <Panel>
                <Section title={t("description")}>
                  <UserText>{description}</UserText>
                </Section>
              </Panel>
            )}
            <TournamentAutoRules
              tournament={tournament}
              maps={maps}
              editable={editable}
            />
            {(editable || source.rules) && (
              <Panel>
                <Section title={t("extraRules")}>
                  {editable ? (
                    <RulesEditor
                      tenant={tenant}
                      tournament={tournament.slug}
                      locale={source.locale}
                      rules={source.rules}
                      translation={source.translation}
                      images={images}
                    />
                  ) : (
                    <MarkdownText imagePrefix={images?.prefix}>
                      {source.rules}
                    </MarkdownText>
                  )}
                </Section>
              </Panel>
            )}
          </Stack>
        </div>
      }
      aside={
        <Panel>
          <TournamentSetupSummary tournament={tournament} />
        </Panel>
      }
    />
  );
}
