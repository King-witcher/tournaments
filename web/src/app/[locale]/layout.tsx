// Os estilos globais (Carbon e temas) entram antes de qualquer componente,
// para os .module.scss virem depois deles na ordem do CSS.
import "../globals.scss";

import type { Metadata, Viewport } from "next";
import { notFound } from "next/navigation";
import { locale as rootLocale } from "next/root-params";
import { hasLocale } from "next-intl";
import { getMessages, getTimeZone, getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { ImpersonationSession } from "@/features/auth/components/impersonation-session";
import { UserMenu } from "@/features/auth/components/user-menu";
import { FeedbackAction } from "@/features/feedback/components/feedback-action";
import { LegalLinks } from "@/features/legal/components/legal-links";
import { NotificationBell } from "@/features/notifications/components/notification-bell";
import { PushSession } from "@/features/push/components/push-session";
import { RealtimeProvider } from "@/features/realtime/components/realtime-provider";
import { RealtimeSession } from "@/features/realtime/components/realtime-session";
import { TenantSwitcher } from "@/features/tenants/components/tenant-switcher";
import { IntlClientProvider } from "@/i18n/intl-client-provider";
import { clientMessages } from "@/i18n/namespaces";
import { routing } from "@/i18n/routing";
import { cn } from "@/shared/lib/cn";
import { plexMono, plexSans } from "@/shared/lib/fonts";
import { SITE_ORIGIN, siteOpenGraph } from "@/shared/lib/link-preview";
import { themeInitScript } from "@/shared/lib/theme";
import { AppContent } from "@/shared/ui/app-content";
import { AppFooter } from "@/shared/ui/app-footer";
import { AppHeader } from "@/shared/ui/app-header";
import { AppShell } from "@/shared/ui/app-shell";
import { HeaderPlaceholder } from "@/shared/ui/header-placeholder";

export function generateStaticParams() {
  return routing.locales.map((locale) => ({ locale }));
}

/**
 * A cor da casca em cada tema (branco e gray 90, `_shell-zone.scss`), que é
 * o topo da tela, na barra do navegador do celular e na faixa da prévia no
 * Discord.
 */
export const viewport: Viewport = {
  themeColor: [
    { media: "(prefers-color-scheme: light)", color: "#ffffff" },
    { media: "(prefers-color-scheme: dark)", color: "#262626" },
  ],
};

export async function generateMetadata(): Promise<Metadata> {
  const [t, tLanding, tNav] = await Promise.all([
    getTranslations("Metadata"),
    getTranslations("Landing"),
    getTranslations("Nav"),
  ]);
  return {
    metadataBase: SITE_ORIGIN,
    // Quem tem título próprio (as páginas abertas) leva o nome do site junto,
    // que é o que a busca mostra.
    title: { default: t("title"), template: `%s · ${tNav("brand")}` },
    description: t("description"),
    // Só as páginas abertas pedem busca (`publicPageMetadata`): o resto é
    // login, conta ou link com token.
    robots: { index: false, follow: false },
    // A imagem é a de opengraph-image.tsx. O nome já está nela e em
    // `og:site_name`, então o título da prévia não o repete.
    openGraph: {
      ...(await siteOpenGraph()),
      title: tLanding("hero.title"),
      description: tLanding("hero.lead"),
    },
    // Grande no Discord e no X, não a miniatura.
    twitter: { card: "summary_large_image" },
  };
}

export default async function LocaleLayout({
  children,
}: LayoutProps<"/[locale]">) {
  const locale = await rootLocale();
  if (!hasLocale(routing.locales, locale)) notFound();
  const [t, messages, timeZone] = await Promise.all([
    getTranslations("Nav"),
    getMessages(),
    getTimeZone(),
  ]);

  return (
    <html
      lang={locale}
      className={cn(plexSans.variable, plexMono.variable)}
      // O script do tema põe data-theme antes da hidratação.
      suppressHydrationWarning
    >
      <head>
        <script
          // biome-ignore lint/security/noDangerouslySetInnerHtml: constante nossa, sem entrada de usuário
          dangerouslySetInnerHTML={{ __html: themeInitScript }}
        />
      </head>
      <body>
        <IntlClientProvider
          locale={locale}
          timeZone={timeZone}
          messages={clientMessages(messages)}
        >
          {/* As páginas dizem o que mostram (LiveUpdates); a conexão abre
              só para quem está logado (RealtimeSession), e a inscrição de
              Web Push acompanha o idioma e a conta (PushSession). */}
          <RealtimeProvider>
            <AppShell>
              <AppHeader
                name={t("brand")}
                skipLabel={t("skipToContent")}
                menuLabels={{ open: t("openMenu"), close: t("closeMenu") }}
              >
                {/* O lugar de cada ação enquanto ela chega: a barra não pula.
                  As que só existem com sessão (comunidades, sininho, feedback) ficam à
                  esquerda: sem sessão, somem sem mexer nas outras. */}
                <Suspense fallback={<HeaderPlaceholder />}>
                  <TenantSwitcher />
                </Suspense>
                <Suspense fallback={<HeaderPlaceholder />}>
                  <NotificationBell />
                </Suspense>
                <Suspense fallback={<HeaderPlaceholder />}>
                  <FeedbackAction />
                </Suspense>
                <Suspense fallback={<HeaderPlaceholder />}>
                  <UserMenu />
                </Suspense>
              </AppHeader>
              <AppContent>
                <Suspense fallback={null}>
                  <ImpersonationSession />
                </Suspense>
                {children}
              </AppContent>
              <AppFooter>
                <LegalLinks />
              </AppFooter>
            </AppShell>
            <Suspense fallback={null}>
              <RealtimeSession />
            </Suspense>
            <Suspense fallback={null}>
              <PushSession />
            </Suspense>
          </RealtimeProvider>
        </IntlClientProvider>
      </body>
    </html>
  );
}
