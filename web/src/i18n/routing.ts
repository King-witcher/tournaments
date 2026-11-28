import { defineRouting } from "next-intl/routing";

/**
 * O idioma não aparece no endereço (`localePrefix: "never"`): vem do cookie
 * `NEXT_LOCALE` e, sem ele, do `Accept-Language`. Por dentro, o proxy reescreve
 * para `/{locale}/...` (o segmento `[locale]`). Endereço antigo com o prefixo
 * (`/pt/...`) volta para o mesmo caminho sem ele e grava o idioma no cookie,
 * que é também como o `LocaleSwitcher` troca de idioma.
 */
export const routing = defineRouting({
  locales: ["pt", "es", "en"],
  defaultLocale: "pt",
  localePrefix: "never",
});
