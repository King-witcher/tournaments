"use client";

import { Download } from "@carbon/icons-react";
import type { ReactNode } from "react";

import { Button } from "@/shared/ui/carbon/button";

type Props = {
  /** O endereço do PDF (`legalPdfHref`). */
  href: string;
  children: ReactNode;
};

/**
 * Baixa o PDF do documento. É um `<a download>` com cara de botão, e não o
 * `ButtonLink`: o destino é um arquivo, que a navegação do Next não abre.
 */
export function LegalPdfDownload({ href, children }: Props) {
  return (
    <Button as="a" href={href} download kind="tertiary" renderIcon={Download}>
      {children}
    </Button>
  );
}
