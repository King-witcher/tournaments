import { Panel } from "@/shared/ui/panel";
import { PageHeaderSkeleton, SectionSkeleton } from "@/shared/ui/skeleton";

/** O chamado carregando: o cabeçalho com a trilha e o metadado, e a conversa. */
export function TicketSkeleton({ label }: { label: string }) {
  return (
    <>
      <PageHeaderSkeleton meta label={label} />
      <Panel>
        <SectionSkeleton rows={3} />
      </Panel>
    </>
  );
}
