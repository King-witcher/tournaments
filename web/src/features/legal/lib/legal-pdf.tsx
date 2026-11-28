import {
  Document,
  Link,
  Page,
  StyleSheet,
  Text,
  View,
} from "@react-pdf/renderer";

import type { LegalBlock, LegalContent, LegalMarks } from "./legal-content";

/** A família registrada em `render-legal-pdf.tsx`. */
export const PDF_FONT = "IBM Plex Sans";

/**
 * O Carbon no papel: a fonte, as cores e a escala de espaço dele, em pontos
 * (1 pt = 1/72 pol.; a escala de 2, 4, 8, 12, 16, 24, 32 e 48 px vale em pt).
 * Cores do tema claro: `text-primary` (gray 100), `text-secondary` (gray 70),
 * `border-subtle` (gray 20) e `link-primary` (blue 60). O corpo é o `body-01`
 * reduzido para leitura impressa (10/16), os títulos de seção, o `heading-02`
 * (semibold), e o do documento, o `heading-04` (28/36).
 */
const COLOR = {
  text: "#161616",
  secondary: "#525252",
  border: "#e0e0e0",
  link: "#0f62fe",
};

const styles = StyleSheet.create({
  page: {
    fontFamily: PDF_FONT,
    fontSize: 10,
    lineHeight: 1.6,
    color: COLOR.text,
    // Sem ligaduras ("fi", "fl"): com elas, quem copia ou busca o texto do
    // PDF perde a letra ("confrmado").
    fontFeatureSettings: { liga: 0 },
    paddingTop: 48,
    paddingBottom: 72,
    paddingHorizontal: 64,
  },
  brand: { fontSize: 10, fontWeight: 600 },
  title: { fontSize: 28, lineHeight: 1.29, marginTop: 32 },
  updated: { color: COLOR.secondary, marginTop: 8 },
  rule: {
    borderBottomWidth: 1,
    borderBottomColor: COLOR.border,
    marginTop: 24,
    marginBottom: 24,
  },
  section: { marginTop: 24 },
  heading: { fontSize: 12, fontWeight: 600, lineHeight: 1.33, marginBottom: 8 },
  block: { marginBottom: 8 },
  item: { flexDirection: "row", marginBottom: 4 },
  marker: { width: 16 },
  itemText: { flex: 1 },
  strong: { fontWeight: 600 },
  link: { color: COLOR.link, textDecoration: "underline" },
  // Pelo `top`, e não pelo `bottom`: no react-pdf 4.9, o elemento `fixed`
  // preso ao fundo de uma página que quebra sai fora da folha. O A4 tem 842 pt
  // de altura, e o rodapé, 18: sobram 32 embaixo.
  footer: {
    position: "absolute",
    top: 792,
    left: 64,
    right: 64,
    flexDirection: "row",
    justifyContent: "space-between",
    borderTopWidth: 1,
    borderTopColor: COLOR.border,
    paddingTop: 8,
    fontSize: 8,
    color: COLOR.secondary,
  },
});

/** As marcas do texto no PDF; os links levam ao site (`origin`, sem barra no fim). */
export function pdfMarks(origin: string): LegalMarks {
  return {
    strong: (chunks) => <Text style={styles.strong}>{chunks}</Text>,
    link: (href, chunks) => (
      <Link src={`${origin}${href}`} style={styles.link}>
        {chunks}
      </Link>
    ),
    mail: (address) => (
      <Link src={`mailto:${address}`} style={styles.link}>
        {address}
      </Link>
    ),
  };
}

function Block({ block }: { block: LegalBlock }) {
  if (block.kind === "text") {
    return <Text style={styles.block}>{block.text}</Text>;
  }
  return (
    <View style={styles.block}>
      {block.items.map((item) => (
        // O travessão é o marcador da lista do Carbon.
        <View key={item.id} style={styles.item} wrap={false}>
          <Text style={styles.marker}>–</Text>
          <Text style={styles.itemText}>{item.text}</Text>
        </View>
      ))}
    </View>
  );
}

type Props = {
  content: LegalContent;
  /** O nome do site, no topo e no rodapé. */
  brand: string;
  /** "Atualizado em …", já no idioma. */
  updated: string;
  /** O endereço do site sem o protocolo, no rodapé. */
  site: string;
  /** O idioma do documento (`lang` do PDF). */
  language: string;
};

/**
 * O documento em A4 para baixar: o mesmo conteúdo da página
 * (`legalContent`), com cara de documento e não de tela. Sem cor de fundo
 * nem enfeite, para imprimir; o rodapé de cada página diz o que é, de quando
 * e a página.
 */
export function LegalPdf({ content, brand, updated, site, language }: Props) {
  return (
    <Document
      title={`${content.title} · ${brand}`}
      author={brand}
      language={language}
    >
      <Page size="A4" style={styles.page}>
        <Text style={styles.brand}>{brand}</Text>
        <Text style={styles.title}>{content.title}</Text>
        <Text style={styles.updated}>{updated}</Text>
        <View style={styles.rule} />
        {content.intro.map((block) => (
          <Block key={block.id} block={block} />
        ))}
        {content.sections.map((section) => (
          <View key={section.id} style={styles.section}>
            {/* O título não fica sozinho no fim da página. */}
            <Text style={styles.heading} minPresenceAhead={48}>
              {section.title}
            </Text>
            {section.blocks.map((block) => (
              <Block key={block.id} block={block} />
            ))}
          </View>
        ))}
        <View style={styles.footer} fixed>
          <Text>
            {brand} · {content.title} · {updated} · {site}
          </Text>
          <Text
            render={({ pageNumber, totalPages }) =>
              `${pageNumber} / ${totalPages}`
            }
          />
        </View>
      </Page>
    </Document>
  );
}
