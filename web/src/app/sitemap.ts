import type { MetadataRoute } from "next";

import { RATING_GUIDE_HREF } from "@/features/ratings/lib/guide-href";
import { SITE_ORIGIN } from "@/shared/lib/link-preview";

/**
 * As páginas abertas a buscadores (`/sitemap.xml`), as que usam
 * `publicPageMetadata`. Um endereço por página, sem `alternates`: o idioma
 * não vai no endereço (`i18n/routing.ts`). Sem `lastModified`, que mudaria a
 * cada build sem a página mudar.
 */
export default function sitemap(): MetadataRoute.Sitemap {
  return ["/", "/veto", RATING_GUIDE_HREF, "/terms", "/privacy"].map(
    (path) => ({ url: new URL(path, SITE_ORIGIN).href }),
  );
}
