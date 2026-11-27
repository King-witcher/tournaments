import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/** A lista carregando. */
export default function Loading() {
  return (
    <>
      <PageHeaderSkeleton breadcrumb="belowLg" />
      <TableSkeleton columns={7} rows={10} />
    </>
  );
}
