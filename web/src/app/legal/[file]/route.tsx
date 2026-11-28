import { LEGAL_DOCS, legalPdfOf } from "@/features/legal/lib/legal-docs";
import { renderLegalPdf } from "@/features/legal/lib/render-legal-pdf";

/** Um arquivo por documento e idioma, todos gerados no build. */
export function generateStaticParams() {
  return Object.values(LEGAL_DOCS).flatMap((doc) =>
    Object.values(doc.pdf).map((file) => ({ file })),
  );
}

/**
 * Os Termos de uso e a Política de privacidade em PDF, em
 * `/legal/<arquivo>.pdf` (os nomes em `LEGAL_DOCS`). Fora do `[locale]`: o
 * idioma está no nome do arquivo, e o proxy do next-intl não passa por aqui
 * (caminho com ponto). `inline`: o link da página baixa (`download`), e quem
 * abre o endereço lê no navegador.
 */
export async function GET(
  _: Request,
  { params }: RouteContext<"/legal/[file]">,
) {
  const { file } = await params;
  const found = legalPdfOf(file);
  if (!found) return new Response(null, { status: 404 });
  const pdf = await renderLegalPdf(found.doc, found.locale);
  return new Response(Buffer.from(pdf, "base64"), {
    headers: {
      "Content-Type": "application/pdf",
      "Content-Disposition": `inline; filename="${file}"`,
      "Cache-Control": "public, max-age=3600",
    },
  });
}
