"use client";

import "./globals.scss";

import { useSyncExternalStore } from "react";

import { StandaloneErrorDocument } from "@/features/errors/components/standalone-error-document";
import { digestOf } from "@/features/errors/lib/digest";

const subscribe = () => () => {};

type SiteLocale = "pt" | "es" | "en";

const isSiteLocale = (value: string | undefined): value is SiteLocale =>
  value === "pt" || value === "es" || value === "en";

/**
 * O idioma como o proxy o escolhe (`i18n/routing.ts`): o cookie do next-intl,
 * senão o do navegador; sem nenhum (ou no servidor), português.
 */
function currentLocale(): SiteLocale {
  const cookie = document.cookie.match(/(?:^|; )NEXT_LOCALE=([a-z]+)/)?.[1];
  const wanted = [cookie, ...navigator.languages.map((l) => l.slice(0, 2))];
  return wanted.find(isSiteLocale) ?? "pt";
}

/**
 * Erro no layout raiz (ou no que o `error.tsx` não alcança): substitui a
 * página inteira, sem o provider do next-intl, por isso o idioma sai do
 * cookie e os textos vêm direto dos arquivos de mensagens.
 */
export default function GlobalError({
  error,
  retry,
}: {
  error: unknown;
  retry: () => void;
}) {
  const locale = useSyncExternalStore<SiteLocale>(
    subscribe,
    currentLocale,
    () => "pt",
  );
  return (
    <StandaloneErrorDocument
      locales={[locale]}
      kind="failed"
      retry={retry}
      digest={digestOf(error)}
    />
  );
}
