import { getTranslations } from "next-intl/server";

import { Link } from "@/shared/ui/link";
import { LEGAL_DOCS } from "../lib/legal-docs";

/** Os links dos dois documentos, no rodapé de toda página (`AppFooter`). */
export async function LegalLinks() {
  const t = await getTranslations("Legal");
  return (
    <>
      <Link href={LEGAL_DOCS.terms.href} size="sm">
        {t("terms.title")}
      </Link>
      <Link href={LEGAL_DOCS.privacy.href} size="sm">
        {t("privacy.title")}
      </Link>
    </>
  );
}
