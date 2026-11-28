import { readFile } from "node:fs/promises";
import path from "node:path";
import { Font, renderToBuffer } from "@react-pdf/renderer";
import type { Locale } from "next-intl";
import { getTranslations } from "next-intl/server";

import { SITE_ORIGIN } from "@/shared/lib/link-preview";
import { legalContent } from "./legal-content";
import { formatLegalDate } from "./legal-date";
import { type LegalDocId, legalUpdatedAt } from "./legal-docs";
import { LegalPdf, PDF_FONT, pdfMarks } from "./legal-pdf";

/** Os arquivos da IBM Plex Sans (latin: cobre pt, es e en), do `@fontsource`. */
const FONT_DIR = "node_modules/@fontsource/ibm-plex-sans/files";
const FONT_FILES = [
  { weight: 400, file: "ibm-plex-sans-latin-400-normal.woff" },
  { weight: 600, file: "ibm-plex-sans-latin-600-normal.woff" },
] as const;

let fonts: Promise<void> | undefined;

/**
 * Registra a fonte uma vez por processo. O react-pdf não lê WOFF2 (o formato
 * do `next/font`), então os WOFF vêm do pacote e entram como data URL: o
 * `readFile` com caminho fixo é o que o build da Vercel segue para levar os
 * arquivos junto. Sem hifenização: a do react-pdf é a do inglês.
 */
function registerFonts() {
  fonts ??= Promise.all(
    FONT_FILES.map(async ({ weight, file }) => {
      const bytes = await readFile(path.join(process.cwd(), FONT_DIR, file));
      return {
        src: `data:font/woff;base64,${bytes.toString("base64")}`,
        fontWeight: weight,
      };
    }),
  ).then((sources) => {
    Font.register({ family: PDF_FONT, fonts: sources });
    Font.registerHyphenationCallback((word) => [word]);
  });
  return fonts;
}

/**
 * O PDF do documento no idioma, em base64 (o que o cache guarda é texto).
 * Com `use cache`, sai no build junto com a rota (`app/legal/[file]`): o
 * conteúdo só muda com um deploy.
 */
export async function renderLegalPdf(doc: LegalDocId, locale: Locale) {
  "use cache";
  const [t, tNav] = await Promise.all([
    getTranslations({ locale, namespace: "Legal" }),
    getTranslations({ locale, namespace: "Nav" }),
    registerFonts(),
  ]);
  const origin = SITE_ORIGIN.origin;
  const pdf = await renderToBuffer(
    <LegalPdf
      content={legalContent(doc, t, pdfMarks(origin))}
      brand={tNav("brand")}
      updated={t("updated", {
        date: formatLegalDate(legalUpdatedAt(doc), locale),
      })}
      site={SITE_ORIGIN.host}
      language={locale}
    />,
  );
  return pdf.toString("base64");
}
