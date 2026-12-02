import type { Locale } from "next-intl";

import { SITE_ORIGIN } from "./link-preview";

/** O idioma do site no formato do `inLanguage` do schema.org (BCP 47). */
const CONTENT_LANGUAGES: Record<Locale, string> = {
  pt: "pt-BR",
  es: "es",
  en: "en-US",
};

/**
 * Os dados estruturados de uma página (schema.org), para o
 * `<script type="application/ld+json">`: o buscador entende o que a página é
 * além do texto. O `<` sai escapado, para nenhum texto fechar o `<script>`.
 * Confira o resultado no https://validator.schema.org.
 */
export function jsonLd(data: Record<string, unknown>): string {
  return JSON.stringify({ "@context": "https://schema.org", ...data }).replace(
    /</g,
    "\\u003c",
  );
}

/**
 * Uma página que é uma ferramenta no navegador (`WebApplication`), de graça
 * (o site é gratuito, Termos de uso), no idioma em que foi servida.
 */
export function webApplication(app: {
  name: string;
  description: string;
  path: string;
  locale: Locale;
}): string {
  return jsonLd({
    "@type": "WebApplication",
    name: app.name,
    description: app.description,
    url: new URL(app.path, SITE_ORIGIN).href,
    inLanguage: CONTENT_LANGUAGES[app.locale],
    applicationCategory: "GameApplication",
    operatingSystem: "Web",
    browserRequirements: "Requires JavaScript",
    offers: { "@type": "Offer", price: "0", priceCurrency: "BRL" },
  });
}
