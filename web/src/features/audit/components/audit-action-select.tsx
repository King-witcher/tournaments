"use client";

import { useTranslations } from "next-intl";

import { SelectItem, SelectItemGroup } from "@/shared/ui/carbon/select";
import { Select } from "@/shared/ui/select";
import { useAuditText } from "../hooks/use-audit-text";
import { type AuditScope, domainActions, SCOPE_DOMAINS } from "../lib/actions";

type Props = {
  scope: AuditScope;
  /** O código, o domínio ou nada (todas). */
  value?: string;
  onChange: (action: string | undefined) => void;
};

/**
 * A ação, num `Select` com um grupo por domínio: "Todas as ações" em cima e,
 * em cada grupo, "Todas de <domínio>" e as ações dele (a API aceita o
 * domínio inteiro). Os textos das ações são os da tabela, sem os detalhes.
 */
export function AuditActionSelect({ scope, value, onChange }: Props) {
  const t = useTranslations("Audit");
  const text = useAuditText();
  return (
    <Select
      labelText={t("filters.action")}
      value={value ?? ""}
      onChange={(event) => onChange(event.target.value || undefined)}
    >
      <SelectItem value="" text={t("filters.allActions")} />
      {SCOPE_DOMAINS[scope].map((domain) => (
        <SelectItemGroup key={domain} label={t(`domains.${domain}.label`)}>
          <SelectItem value={domain} text={t(`domains.${domain}.all`)} />
          {domainActions(domain).map((action) => (
            <SelectItem
              key={action}
              value={action}
              text={text.actionName(action)}
            />
          ))}
        </SelectItemGroup>
      ))}
    </Select>
  );
}
