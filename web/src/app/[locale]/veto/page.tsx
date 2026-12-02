import type { Metadata, ResolvingMetadata } from "next";
import { getTranslations } from "next-intl/server";
import { Suspense } from "react";
import { NewVetoRoom } from "@/features/veto-rooms/components/new-veto-room";
import { VetoRoomStructuredData } from "@/features/veto-rooms/components/veto-room-structured-data";
import { publicPageMetadata } from "@/shared/lib/link-preview";
import { Page } from "@/shared/ui/page";
import { PageHeader } from "@/shared/ui/page-header";
import { Panel } from "@/shared/ui/panel";
import { FormSkeleton } from "@/shared/ui/skeleton";

/**
 * O título e a descrição da busca e da prévia dizem o jogo e as palavras que
 * quem procura digita ("veto de mapas"); o da página continua "Sala de veto".
 */
export async function generateMetadata(
  _: PageProps<"/[locale]/veto">,
  parent: ResolvingMetadata,
): Promise<Metadata> {
  const t = await getTranslations("Metadata.veto");
  const texts = { title: t("title"), description: t("description") };
  return {
    ...texts,
    ...(await publicPageMetadata("/veto", texts, parent)),
  };
}

export default async function NewVetoRoomPage() {
  const t = await getTranslations("VetoRoom");
  return (
    <Page>
      <PageHeader title={t("title")} meta={t("description")} />
      <Panel>
        <Suspense fallback={<FormSkeleton label={false} />}>
          <NewVetoRoom />
        </Suspense>
      </Panel>
      <VetoRoomStructuredData />
    </Page>
  );
}
