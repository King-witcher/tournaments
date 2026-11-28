"use client";

import { useTranslations } from "next-intl";

import { Checkbox } from "@/shared/ui/checkbox";
import { Link } from "@/shared/ui/link";
import { RequiredLabel } from "@/shared/ui/required-label";
import { LEGAL_DOCS, MIN_AGE } from "../lib/legal-docs";

type Props = {
  checked: boolean;
  onChange: (checked: boolean) => void;
};

/**
 * O aceite dos Termos de uso ao criar a conta, com a idade mínima: um
 * `Checkbox` do Carbon, desmarcado, depois dos campos e antes do botão. É
 * `required`: o `useFormValidity` do formulário segura o envio até ser
 * marcado, e a API confere de novo (`accept_terms`). A Política de
 * privacidade fica na linha de ajuda, fora do aceite: ela informa, não é
 * contrato. Os dois links abrem em outra aba, para o formulário não se perder.
 */
export function TermsCheckbox({ checked, onChange }: Props) {
  const t = useTranslations("Auth.terms");
  return (
    <Checkbox
      required
      checked={checked}
      onChange={onChange}
      labelText={
        <RequiredLabel required>
          {t.rich("accept", {
            age: MIN_AGE,
            terms: (chunks) => (
              <Link href={LEGAL_DOCS.terms.href} inline newTab>
                {chunks}
              </Link>
            ),
          })}
        </RequiredLabel>
      }
      helperText={t.rich("privacy", {
        privacy: (chunks) => (
          <Link href={LEGAL_DOCS.privacy.href} inline newTab size="sm">
            {chunks}
          </Link>
        ),
      })}
    />
  );
}
