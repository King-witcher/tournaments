import type { Locale } from "next-intl";

/** Os dois documentos do site. */
export type LegalDocId = "terms" | "privacy";

/** Quem responde pelo site e pelos dados (o controlador, na LGPD). */
export const LEGAL_OWNER = "Giuseppe Lanna";

/** Para onde vão pedidos sobre dados, denúncias e dúvidas. */
export const CONTACT_EMAIL = "contato@telefrag.com.br";

/** Idade mínima para ter conta (a do Discord). */
export const MIN_AGE = 13;

/**
 * Cada documento: a página, a data da versão em vigor (mudou o texto em
 * `messages/<idioma>/Legal.json`, mude a data aqui) e o PDF de cada idioma,
 * em `/legal/<arquivo>` (`app/legal/[file]/route.tsx`). O nome do arquivo é
 * o que a pessoa vê ao baixar.
 */
export const LEGAL_DOCS: Record<
  LegalDocId,
  { href: `/${string}`; updated: string; pdf: Record<Locale, string> }
> = {
  terms: {
    href: "/terms",
    updated: "2026-11-28",
    pdf: {
      pt: "telefrag-termos-de-uso.pdf",
      es: "telefrag-terminos-de-uso.pdf",
      en: "telefrag-terms-of-use.pdf",
    },
  },
  privacy: {
    href: "/privacy",
    updated: "2026-11-28",
    pdf: {
      pt: "telefrag-politica-de-privacidade.pdf",
      es: "telefrag-politica-de-privacidad.pdf",
      en: "telefrag-privacy-policy.pdf",
    },
  },
};

/** O endereço do PDF do documento no idioma. */
export function legalPdfHref(doc: LegalDocId, locale: Locale) {
  return `/legal/${LEGAL_DOCS[doc].pdf[locale]}`;
}

/** O documento e o idioma de um arquivo de `/legal/`, se existir. */
export function legalPdfOf(file: string) {
  for (const doc of Object.keys(LEGAL_DOCS) as LegalDocId[]) {
    for (const [locale, name] of Object.entries(LEGAL_DOCS[doc].pdf)) {
      if (name === file) return { doc, locale: locale as Locale };
    }
  }
  return undefined;
}

/** A data da versão, ao meio-dia UTC: o mesmo dia em qualquer fuso. */
export function legalUpdatedAt(doc: LegalDocId) {
  return new Date(`${LEGAL_DOCS[doc].updated}T12:00:00Z`);
}
