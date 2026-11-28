import type { Metadata, ResolvingMetadata } from "next";
import { getTranslations } from "next-intl/server";

import { LegalPage } from "@/features/legal/components/legal-page";
import { LEGAL_DOCS } from "@/features/legal/lib/legal-docs";
import { publicPageMetadata } from "@/shared/lib/link-preview";

export async function generateMetadata(
  _: PageProps<"/[locale]/privacy">,
  parent: ResolvingMetadata,
): Promise<Metadata> {
  const t = await getTranslations("Legal");
  const preview = {
    title: t("privacy.title"),
    description: t("privacy.description"),
  };
  return {
    ...preview,
    ...(await publicPageMetadata(LEGAL_DOCS.privacy.href, preview, parent)),
  };
}

/** A Política de privacidade, pública e estática. */
export default function PrivacyPage() {
  return <LegalPage doc="privacy" />;
}
