import { getLocale, getTranslations } from "next-intl/server";

import { webApplication } from "@/shared/lib/json-ld";

/** O que o site é, para o buscador (schema.org), na apresentação. */
export async function LandingStructuredData() {
  const [locale, t, tNav] = await Promise.all([
    getLocale(),
    getTranslations("Metadata"),
    getTranslations("Nav"),
  ]);
  return (
    <script
      type="application/ld+json"
      // biome-ignore lint/security/noDangerouslySetInnerHtml: JSON dos nossos textos, com o `<` escapado (`jsonLd`)
      dangerouslySetInnerHTML={{
        __html: webApplication({
          name: tNav("brand"),
          description: t("description"),
          path: "/",
          locale,
        }),
      }}
    />
  );
}
