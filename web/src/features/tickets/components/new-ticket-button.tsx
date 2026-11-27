"use client";

import { useTranslations } from "next-intl";
import { useRef, useState } from "react";

import { Button } from "@/shared/ui/button";
import { NewTicketModal, type TicketSeriesTarget } from "./new-ticket-modal";

type Props = {
  tenant: string;
  tournament: string;
  /** `primary` na lista de chamados; `secondary` no "Relatar problema" da série. */
  kind?: "primary" | "secondary" | "tertiary";
  size?: "sm" | "md";
  /** Pela série: o botão vira "Relatar problema" e o chamado vai com ela. */
  series?: TicketSeriesTarget;
};

/**
 * "Abrir chamado" (ou, na série, "Relatar problema"): abre o `NewTicketModal`;
 * ao fechar sem abrir, o foco volta aqui.
 */
export function NewTicketButton({
  tenant,
  tournament,
  kind = "primary",
  size,
  series,
}: Props) {
  const t = useTranslations("Tickets");
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const label = series ? t("report") : t("open");

  return (
    <>
      <Button
        ref={trigger}
        kind={kind}
        size={size}
        onClick={() => setOpen(true)}
      >
        {label}
      </Button>
      {open && (
        <NewTicketModal
          tenant={tenant}
          tournament={tournament}
          title={label}
          series={series}
          returnFocusTo={trigger}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}
