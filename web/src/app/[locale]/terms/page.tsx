import type { Metadata, ResolvingMetadata } from "next";
import { getTranslations } from "next-intl/server";

import { LegalPage } from "@/features/legal/components/legal-page";
import { LEGAL_DOCS } from "@/features/legal/lib/legal-docs";
import { publicPageMetadata } from "@/shared/lib/link-preview";

export async function generateMetadata(
  _: PageProps<"/[locale]/terms">,
  parent: ResolvingMetadata,
): Promise<Metadata> {
  const t = await getTranslations("Legal");
  const preview = {
    title: t("terms.title"),
    description: t("terms.description"),
  };
  return {
    ...preview,
    ...(await publicPageMetadata(LEGAL_DOCS.terms.href, preview, parent)),
  };
}

/** Os Termos de uso, públicos e estáticos. */
export default function TermsPage() {
  return <LegalPage doc="terms" />;
}
