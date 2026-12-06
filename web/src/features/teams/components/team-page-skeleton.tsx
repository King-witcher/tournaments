import {
  PageHeaderSkeleton,
  SectionSkeleton,
  TableSkeleton,
} from "@/shared/ui/skeleton";

/** A página do time carregando: o cabeçalho, os jogadores e as séries. */
export function TeamPageSkeleton({ label }: { label: string }) {
  return (
    <>
      <PageHeaderSkeleton meta label={label} />
      <SectionSkeleton rows={1} />
      <TableSkeleton columns={4} rows={3} />
    </>
  );
}
