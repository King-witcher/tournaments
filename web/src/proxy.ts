import { type NextFetchEvent, NextRequest, NextResponse } from "next/server";
import createMiddleware from "next-intl/middleware";

import { SESSION_COOKIE } from "./features/auth/lib/session-cookie";
import { refuseScanner } from "./features/scanners/lib/refuse-scanner";
import { routing } from "./i18n/routing";

const intl = createMiddleware(routing);

/** A rota do início de quem entrou (`app/[locale]/me`), servida em `/`. */
const SIGNED_IN_HOME = "/me";

/**
 * O que tem idioma: tudo, exceto rotas internas do Next/Vercel, os ícones gerados
 * (`/icon`, `/apple-icon`, sem extensão) e arquivos com extensão (`/sw.js`,
 * `/manifest.webmanifest`).
 */
const HAS_LOCALE = /^\/(?!api|_next|_vercel|icon$|apple-icon$|.*\..*)/;

/**
 * Primeiro, os scanners de vulnerabilidade (`refuseScanner`), e por isso o proxy
 * também roda nos caminhos sem idioma.
 *
 * Depois, o idioma (next-intl), que não vai no endereço (`i18n/routing.ts`): o
 * next-intl reescreve `/x` para `/{locale}/x`. No início, quem vê o quê: sem o
 * cookie de sessão, a apresentação do site, estática (`app/[locale]/(home)`),
 * sai pronta sem esperar nada; com ele, o mesmo endereço mostra o início de
 * quem entrou (`/me`, que não aparece na barra: aberto direto, volta para `/`).
 * Aqui não se pergunta à API, para a apresentação não esperar por ela: cookie
 * de sessão vencida também cai em `/me`, e sai de lá (`ClearExpiredSession`), o
 * que traz a apresentação.
 */
export default function proxy(request: NextRequest, event: NextFetchEvent) {
  const refused = refuseScanner(request, event);
  if (refused) {
    return refused;
  }
  const { pathname, search } = request.nextUrl;
  if (!HAS_LOCALE.test(pathname)) {
    return NextResponse.next();
  }
  if (pathname === SIGNED_IN_HOME) {
    return NextResponse.redirect(new URL(`/${search}`, request.url));
  }
  if (pathname === "/" && request.cookies.has(SESSION_COOKIE)) {
    // O next-intl reescreve este para `/{locale}/me`, com o idioma resolvido.
    const home = request.nextUrl.clone();
    home.pathname = SIGNED_IN_HOME;
    return intl(new NextRequest(home, { headers: request.headers }));
  }
  return intl(request);
}

export const config = {
  // Tudo, exceto o que é pedido às dezenas por página e só um endereço exato
  // alcança: os arquivos do build, as imagens otimizadas e as imagens e os
  // sons de `public/`.
  matcher:
    "/((?!_next/static|_next/image|_vercel|icon$|apple-icon$|.*\\.webp$|.*\\.mp3$).*)",
};
