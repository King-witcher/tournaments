import { BarChartSkeleton } from "@/shared/ui/bar-chart";
import { Stack } from "@/shared/ui/carbon/stack";
import { TableSkeleton, TileGridSkeleton } from "@/shared/ui/skeleton";

/**
 * As estatísticas carregando, na forma delas: os números do resumo, o
 * gráfico dos mapas e a tabela. `focus`: as tabelas de um time ou pessoa.
 */
export function StatisticsSkeleton({ focus = false }: { focus?: boolean }) {
  if (focus) {
    return (
      <Stack gap={6}>
        <TableSkeleton columns={7} />
        <TableSkeleton columns={6} />
      </Stack>
    );
  }
  return (
    <Stack gap={7}>
      <TileGridSkeleton count={4} />
      <BarChartSkeleton categories={10} grouped />
      <TableSkeleton columns={8} />
    </Stack>
  );
}
