import { BarChartSkeleton } from "@/shared/ui/bar-chart";
import { DropdownSkeleton } from "@/shared/ui/carbon/dropdown";
import { Stack } from "@/shared/ui/carbon/stack";
import { ChartGrid } from "@/shared/ui/chart-grid";
import { ChartPanel } from "@/shared/ui/chart-panel";
import { DonutChartSkeleton } from "@/shared/ui/donut-chart";
import { FormRow } from "@/shared/ui/form-row";
import { TileGridSkeleton } from "@/shared/ui/skeleton";

/**
 * As estatísticas carregando, na forma delas: os filtros (com `filters`, o
 * número de campos), os números do resumo, a rosca dos placares e os gráficos
 * dos mapas. Os títulos dos painéis ficam vazios (` `): o esqueleto não
 * sabe quais gráficos vêm.
 */
export function StatisticsSkeleton({ filters = 3 }: { filters?: number }) {
  return (
    <Stack gap={8}>
      {filters > 0 && (
        <FormRow columns={4}>
          {Array.from({ length: filters }, (_, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: campos fixos, sem identidade.
            <DropdownSkeleton key={i} />
          ))}
        </FormRow>
      )}
      <TileGridSkeleton count={4} />
      <ChartGrid>
        <ChartPanel title={" "}>
          <DonutChartSkeleton />
        </ChartPanel>
        <ChartPanel title={" "}>
          <BarChartSkeleton categories={7} />
        </ChartPanel>
        <ChartPanel title={" "}>
          <BarChartSkeleton categories={7} legend />
        </ChartPanel>
        <ChartPanel title={" "}>
          <BarChartSkeleton categories={7} />
        </ChartPanel>
      </ChartGrid>
    </Stack>
  );
}
