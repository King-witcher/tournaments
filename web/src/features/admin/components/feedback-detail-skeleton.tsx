import { PageColumns } from "@/shared/ui/page-columns";
import { Panel } from "@/shared/ui/panel";
import { PageHeaderSkeleton, SectionSkeleton } from "@/shared/ui/skeleton";

/** O detalhe do feedback carregando: o cabeçalho, a mensagem, o contexto e a nota. */
export function FeedbackDetailSkeleton() {
  return (
    <>
      <PageHeaderSkeleton meta />
      <PageColumns
        main={
          <>
            <Panel>
              <SectionSkeleton rows={3} />
            </Panel>
            <Panel>
              <SectionSkeleton rows={6} />
            </Panel>
          </>
        }
        aside={
          <Panel>
            <SectionSkeleton rows={2} />
          </Panel>
        }
      />
    </>
  );
}
