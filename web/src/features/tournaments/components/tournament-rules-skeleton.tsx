import { MapGridSkeleton } from "@/features/maps/components/map-grid-skeleton";
import { SkeletonText } from "@/shared/ui/carbon/skeleton-text";
import { Stack } from "@/shared/ui/carbon/stack";
import { PageColumns } from "@/shared/ui/page-columns";
import { Panel } from "@/shared/ui/panel";
import { SectionSkeleton, TabLoading } from "@/shared/ui/skeleton";
import styles from "./tournament-rules.module.scss";

/**
 * As Regras carregando, nas duas colunas da seção: na principal, na largura
 * de leitura e dentro do `Panel`, o texto gerado do formato, em linhas, e
 * embaixo a grade dos mapas do pool, que ocupa bem mais que uma linha; na
 * estreita, o resumo do formato.
 */
export function TournamentRulesSkeleton({ label }: { label: string }) {
  return (
    <TabLoading label={label}>
      <PageColumns
        main={
          <div className={styles.reading}>
            <Panel>
              <Stack gap={7}>
                <SectionSkeleton rows={6} />
                <div aria-hidden>
                  <Stack gap={5}>
                    <SkeletonText heading width="40%" />
                    <MapGridSkeleton />
                  </Stack>
                </div>
              </Stack>
            </Panel>
          </div>
        }
        aside={
          <Panel>
            <SectionSkeleton rows={6} />
          </Panel>
        }
      />
    </TabLoading>
  );
}
