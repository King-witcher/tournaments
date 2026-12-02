import type { MetadataRoute } from "next";

import { SITE_ORIGIN } from "@/shared/lib/link-preview";

/**
 * O `/robots.txt`: libera tudo e aponta o sitemap. Nenhuma rota é barrada
 * aqui: o Twitterbot respeita o arquivo e deixaria de montar a prévia, e o
 * buscador barrado nem leria o `noindex` das páginas fechadas (no layout) e
 * de fora da produção (`next.config.ts`).
 */
export default function robots(): MetadataRoute.Robots {
  return {
    rules: { userAgent: "*", allow: "/" },
    sitemap: new URL("/sitemap.xml", SITE_ORIGIN).href,
  };
}
