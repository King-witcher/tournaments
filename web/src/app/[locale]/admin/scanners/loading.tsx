import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/** Os banimentos carregando. */
export default function Loading() {
  return (
    <>
      <PageHeaderSkeleton breadcrumb="belowLg" />
      <TableSkeleton columns={2} rows={5} />
    </>
  );
}
