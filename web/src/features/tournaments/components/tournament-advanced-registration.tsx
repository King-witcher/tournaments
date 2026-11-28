import { useTranslations } from "next-intl";
import { memo, useState } from "react";

import { Accordion } from "@/shared/ui/carbon/accordion";
import { Checkbox } from "@/shared/ui/checkbox";
import type { TournamentValues } from "../lib/form-values";
import { sameValues } from "../lib/same-values";
import { FormAccordionItem } from "./form-accordion-item";

/** Os campos do formulário que o bloco lê. */
const KEYS = ["reserveSignup"] as const;

type Props = {
  values: Pick<TournamentValues, (typeof KEYS)[number]>;
  onChange: (patch: Partial<TournamentValues>) => void;
  /** Encerrado: só para leitura. */
  readOnly: boolean;
};

/**
 * As opções avançadas da inscrição no TDM, recolhidas com o resumo no
 * título (quase ninguém muda): se o membro fora dos times entra sozinho como
 * reserva depois do início. A organização adiciona reservas de qualquer
 * jeito, na seção Times.
 */
export const TournamentAdvancedRegistration = memo(
  function TournamentAdvancedRegistration({
    values,
    onChange,
    readOnly,
  }: Props) {
    const t = useTranslations("TournamentForm.advancedRegistration");
    const [open, setOpen] = useState(false);

    return (
      <Accordion>
        <FormAccordionItem
          title={t("title")}
          summary={t(values.reserveSignup ? "summaryOn" : "summaryOff")}
          group="advancedRegistration"
          open={open}
          onToggle={setOpen}
        >
          <Checkbox
            labelText={t("reserveSignup")}
            helperText={t("reserveSignupHint")}
            name="reserveSignup"
            checked={values.reserveSignup}
            readOnly={readOnly}
            onChange={(reserveSignup) => onChange({ reserveSignup })}
          />
        </FormAccordionItem>
      </Accordion>
    );
  },
  sameValues(KEYS),
);
