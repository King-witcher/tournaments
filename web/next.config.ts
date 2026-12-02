import path from "node:path";
import type { NextConfig } from "next";
import createNextIntlPlugin from "next-intl/plugin";

// O Sass do Carbon (node_modules/@carbon/*/scss) usa @use relativos com
// subpasta ('./theme/theme', 'scss/generated/...') que o importador do
// sass-loader embutido no Turbopack não acha. Aqui o Sass resolve tudo
// sozinho, como na linha de comando: sem o importador do webpack, com
// node_modules como load path (é assim que `@use "@carbon/react/..."` acha
// o pacote) e src (`@use "shared/ui/columns"` acha as nossas parciais).
const sassLoader = {
  loader: "sass-loader",
  options: {
    api: "modern",
    webpackImporter: false,
    sassOptions: {
      loadPaths: [path.resolve("node_modules"), path.resolve("src")],
      // Os avisos de depreciação do Sass dentro do Carbon não são nossos.
      quietDeps: true,
    },
  },
};

const nextConfig: NextConfig = {
  // Nada de anunciar a stack (`X-Powered-By: Next.js`).
  poweredByHeader: false,
  cacheComponents: true,
  partialPrefetching: true,
  // A recuperação de senha virou entrar por email. Os emails já mandados
  // continuam levando a algum lugar: o link de antes vale menos que o pedido
  // novo, e a página diz que ele expirou (a query e o `#token` vão junto, sem uso).
  // A aba Sobre da comunidade saiu (a descrição ficou no cabeçalho): o endereço
  // antigo leva à página dela. Editar torneio virou a aba Configurações. Sem
  // idioma, o proxy acrescenta o prefixo e cai aqui.
  async redirects() {
    return [
      {
        source: "/:locale(pt|es|en)/login/forgot",
        destination: "/:locale/login/email",
        permanent: false,
      },
      {
        source: "/:locale(pt|es|en)/login/reset",
        destination: "/:locale/login/email?expired=1",
        permanent: false,
      },
      {
        source: "/:locale(pt|es|en)/:tenant/about",
        destination: "/:locale/:tenant",
        permanent: false,
      },
      {
        source: "/:locale(pt|es|en)/:tenant/:tournament/edit",
        destination: "/:locale/:tenant/:tournament/settings",
        permanent: false,
      },
    ];
  },
  // Nenhuma página abre dentro de um iframe (clickjacking: outro site
  // esconderia a página e faria a pessoa clicar nela sem ver). O
  // `frame-ancestors` é o atual; o `X-Frame-Options`, o dos navegadores
  // antigos. O CSP só tem essa diretiva, então não mexe em script nenhum.
  async headers() {
    return [
      {
        source: "/(.*)",
        headers: [
          { key: "Content-Security-Policy", value: "frame-ancestors 'none'" },
          { key: "X-Frame-Options", value: "DENY" },
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
        ],
      },
      // A sala de veto tem o token na URL: nada de mandar o endereço a outro
      // site nem de indexar (o último cabeçalho igual é o que vale).
      ...["/veto/:token", "/:locale(pt|es|en)/veto/:token"].map((source) => ({
        source,
        headers: [
          { key: "Referrer-Policy", value: "no-referrer" },
          { key: "X-Robots-Tag", value: "noindex, nofollow" },
        ],
      })),
      // Os sons do veto (em subpastas) levam o hash do conteúdo no nome:
      // outro conteúdo é outro endereço, e o navegador guarda o arquivo para
      // sempre.
      {
        source: "/sounds/:path*",
        headers: [
          {
            key: "Cache-Control",
            value: "public, max-age=31536000, immutable",
          },
        ],
      },
      // Fora da produção (staging, prévias da Vercel), nada aparece em busca,
      // nem as páginas abertas, as imagens e o sitemap (`INDEXABLE`, em
      // `shared/lib/link-preview.ts`). O `robots.txt` continua liberando
      // tudo: barrado, o buscador nem lê este cabeçalho.
      ...(process.env.VERCEL_ENV === "production"
        ? []
        : [
            {
              source: "/(.*)",
              headers: [{ key: "X-Robots-Tag", value: "noindex, nofollow" }],
            },
          ]),
    ];
  },
  images: {
    // Avatares do Discord.
    remotePatterns: [
      {
        protocol: "https",
        hostname: "cdn.discordapp.com",
        pathname: "/avatars/**",
      },
    ],
  },
  experimental: {
    // Os ícones do Carbon vêm de um índice com milhares de módulos: importa
    // só os usados. O @carbon/react aqui não muda nada no Turbopack (o
    // índice dele tem "use client" e efeito colateral declarado, e sai
    // inteiro, 0,8 MB, em toda página que o importa): os componentes vêm de
    // src/shared/ui/carbon/, um módulo "use client" pequeno por pasta.
    optimizePackageImports: ["@carbon/icons-react"],
    // O .scss passa pelo sass-loader configurado abaixo, não pelo embutido.
    turbopackUseBuiltinSass: false,
  },
  turbopack: {
    rules: {
      // `x.module.scss` sai como `x.module.css` (CSS Module); o resto, como
      // CSS global. Todas as regras que casam rodam, por isso a condição.
      "*.module.scss": { loaders: [sassLoader], as: "*.module.css" },
      "*.scss": {
        condition: { not: { path: /\.module\.scss$/ } },
        loaders: [sassLoader],
        as: "*.css",
      },
    },
  },
};

const withNextIntl = createNextIntlPlugin();

export default withNextIntl(nextConfig);
