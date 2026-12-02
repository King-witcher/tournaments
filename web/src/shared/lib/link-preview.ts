import type { Metadata, ResolvingMetadata } from "next";
import type { Locale } from "next-intl";
import { getLocale, getTranslations } from "next-intl/server";

import { routing } from "@/i18n/routing";

const productionHost = process.env.VERCEL_PROJECT_PRODUCTION_URL;

/**
 * A base das URLs relativas das tags (`canonical`, `og:url`): o domínio de
 * produção em toda implantação, inclusive no staging, que não deve concorrer
 * com ele em busca nenhuma.
 */
export const SITE_ORIGIN = new URL(
  productionHost ? `https://${productionHost}` : "http://localhost:4001",
);

/**
 * Só a produção aparece em busca. O staging e as prévias da Vercel também
 * saem com `X-Robots-Tag: noindex` em toda resposta (`next.config.ts`): o
 * `canonical` para a produção é só uma dica, e o buscador indexaria as duas.
 */
export const INDEXABLE = process.env.VERCEL_ENV === "production";

/** O idioma do site no formato do `og:locale`. */
const OG_LOCALES: Record<Locale, string> = {
  pt: "pt_BR",
  es: "es_LA",
  en: "en_US",
};

/**
 * O que toda prévia de link tem em Open Graph. Quem define `openGraph` troca o
 * do layout inteiro, então parte daqui e acrescenta título, descrição e imagem.
 */
export async function siteOpenGraph(locale?: Locale) {
  const current = locale ?? (await getLocale());
  const t = await getTranslations({ locale: current, namespace: "Nav" });
  return {
    siteName: t("brand"),
    type: "website" as const,
    locale: OG_LOCALES[current],
    alternateLocale: routing.locales
      .filter((other) => other !== current)
      .map((other) => OG_LOCALES[other]),
  };
}

/**
 * As tags de uma página aberta a buscadores (o layout deixa as outras de fora,
 * e `sitemap.ts` lista as abertas: página aberta nova entra lá também):
 * o endereço canônico e a prévia com a imagem do site. O endereço é um só para
 * os três idiomas (`i18n/routing.ts`): o buscador lê o do `Accept-Language`
 * dele, e sem ele o português.
 */
export async function publicPageMetadata(
  path: string,
  preview: { title: string; description: string },
  parent: ResolvingMetadata,
): Promise<Metadata> {
  return {
    alternates: { canonical: path },
    robots: { index: INDEXABLE, follow: INDEXABLE },
    openGraph: {
      ...(await siteOpenGraph()),
      ...preview,
      url: path,
      images: (await parent).openGraph?.images,
    },
  };
}
