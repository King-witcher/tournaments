"use client";

import { useTranslations } from "next-intl";
import { useOptimistic } from "react";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import { SelectItem } from "@/shared/ui/carbon/select";
import { FormRow } from "@/shared/ui/form-row";
import { Select } from "@/shared/ui/select";
import {
  FEEDBACK_FILTERS,
  type FeedbackFilter,
  type FeedbackQuery,
  feedbackHref,
} from "../lib/admin-query";

/**
 * O estado que a lista mostra (abertos, novos, vistos, resolvidos,
 * arquivados, todos):
 * trocar muda o endereço e volta à página 1; o campo mostra a escolha na
 * hora, e a tabela fica em esqueleto até chegar.
 */
export function FeedbackFilterSelect({ query }: { query: FeedbackQuery }) {
  const t = useTranslations("Admin.feedback");
  const { navigate } = useSearchTransition();
  const [shown, setShown] = useOptimistic(query.status ?? "open");
  return (
    <FormRow columns={4}>
      <Select
        labelText={t("filter")}
        value={shown}
        onChange={(event) => {
          const status = event.target.value as FeedbackFilter;
          navigate(feedbackHref({ status }), () => setShown(status));
        }}
      >
        {FEEDBACK_FILTERS.map((filter) => (
          <SelectItem
            key={filter}
            value={filter}
            text={t(`filters.${filter}`)}
          />
        ))}
      </Select>
    </FormRow>
  );
}
