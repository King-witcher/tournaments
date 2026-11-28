"use client";

import { Link } from "@/shared/ui/carbon/link";

/**
 * O email de contato no meio do texto. É o `Link` do Carbon direto, e não o
 * da `shared/ui`: `mailto:` não é página do site, e o do i18n poria o idioma
 * na frente.
 */
export function LegalMailLink({ address }: { address: string }) {
  return (
    <Link href={`mailto:${address}`} inline size="lg">
      {address}
    </Link>
  );
}
