import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/** Os banimentos carregando. */
export default function Loading() {
  return (
    <>
      <PageHeaderSkeleton breadcrumb={false} />
      <TableSkeleton columns={2} rows={5} />
    </>
  );
}
