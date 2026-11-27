import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/** A lista do feedback carregando. */
export default function Loading() {
  return (
    <>
      <PageHeaderSkeleton breadcrumb="belowLg" />
      <TableSkeleton columns={6} rows={10} />
    </>
  );
}
