import { ListItem, UnorderedList } from "@/shared/ui/carbon/list";
import { Stack } from "@/shared/ui/carbon/stack";
import { Link } from "@/shared/ui/link";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import type {
  LegalBlock,
  LegalContent,
  LegalMarks,
} from "../lib/legal-content";
import { LegalMailLink } from "./legal-mail-link";

/** As marcas do texto na página: os links do site e o email de contato. */
export const WEB_MARKS: LegalMarks = {
  strong: (chunks) => <strong>{chunks}</strong>,
  link: (href, chunks) => (
    <Link href={href} inline size="lg">
      {chunks}
    </Link>
  ),
  mail: (address) => <LegalMailLink address={address} />,
};

function Block({ block }: { block: LegalBlock }) {
  if (block.kind === "text") return <p>{block.text}</p>;
  return (
    // `isExpressive`: o corpo do `body-02`, igual aos parágrafos.
    <UnorderedList isExpressive>
      {block.items.map((item) => (
        <ListItem key={item.id}>{item.text}</ListItem>
      ))}
    </UnorderedList>
  );
}

/**
 * Um documento do site (`legalContent`) para ler na tela: a abertura e uma
 * `Section` por assunto, num `Panel` só, como o artigo do rating. O PDF
 * (`LegalPdf`) desenha o mesmo conteúdo.
 */
export function LegalDocument({ content }: { content: LegalContent }) {
  return (
    <Panel>
      <Stack gap={7}>
        <Stack gap={5}>
          {content.intro.map((block) => (
            <Block key={block.id} block={block} />
          ))}
        </Stack>
        {content.sections.map((section) => (
          <Section key={section.id} title={section.title}>
            {section.blocks.map((block) => (
              <Block key={block.id} block={block} />
            ))}
          </Section>
        ))}
      </Stack>
    </Panel>
  );
}
