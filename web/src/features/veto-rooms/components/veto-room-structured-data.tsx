import { getLocale, getTranslations } from "next-intl/server";

import { webApplication } from "@/shared/lib/json-ld";

/** O que a sala de veto avulsa é, para o buscador (schema.org), em `/veto`. */
export async function VetoRoomStructuredData() {
  const [locale, t] = await Promise.all([
    getLocale(),
    getTranslations("Metadata.veto"),
  ]);
  return (
    <script
      type="application/ld+json"
      // biome-ignore lint/security/noDangerouslySetInnerHtml: JSON dos nossos textos, com o `<` escapado (`jsonLd`)
      dangerouslySetInnerHTML={{
        __html: webApplication({
          name: t("title"),
          description: t("description"),
          path: "/veto",
          locale,
        }),
      }}
    />
  );
}
