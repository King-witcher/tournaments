import { getLocale, getTranslations } from "next-intl/server";

import { Page } from "@/shared/ui/page";
import { PageHeader } from "@/shared/ui/page-header";
import { legalContent } from "../lib/legal-content";
import { formatLegalDate } from "../lib/legal-date";
import {
  type LegalDocId,
  legalPdfHref,
  legalUpdatedAt,
} from "../lib/legal-docs";
import { LegalDocument, WEB_MARKS } from "./legal-document";
import { LegalPdfDownload } from "./legal-pdf-download";

/**
 * A página de um documento (Termos de uso, Política de privacidade), pública
 * e estática: o título, a data da versão, o PDF para baixar e o texto.
 */
export async function LegalPage({ doc }: { doc: LegalDocId }) {
  const [t, locale] = await Promise.all([
    getTranslations("Legal"),
    getLocale(),
  ]);
  const content = legalContent(doc, t, WEB_MARKS);
  return (
    <Page>
      <PageHeader
        title={content.title}
        meta={t("updated", {
          date: formatLegalDate(legalUpdatedAt(doc), locale),
        })}
        actions={
          <LegalPdfDownload href={legalPdfHref(doc, locale)}>
            {t("download")}
          </LegalPdfDownload>
        }
      />
      <LegalDocument content={content} />
    </Page>
  );
}
