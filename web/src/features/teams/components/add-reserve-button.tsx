"use client";

import { Add } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { type RefObject, useRef, useState } from "react";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { focusIfLost } from "@/shared/lib/focus";
import { Button } from "@/shared/ui/button";
import { ComboBox } from "@/shared/ui/combo-box";
import { FormModal } from "@/shared/ui/form-modal";
import { RESERVES_ID } from "../lib/focus";

/** Quem pode virar reserva: `dropped`, saiu do torneio e volta. */
export type ReserveCandidate = {
  userId: number;
  nickname: string;
  dropped: boolean;
};

type Props = {
  tenant: string;
  tournament: string;
  /** Membros ativos fora dos times: os não inscritos e quem saiu do torneio. */
  candidates: ReserveCandidate[];
};

/**
 * "Adicionar reserva", ao lado do título dos reservas, para a organização com
 * o TDM em andamento (mesmo com a entrada pelo botão desligada): abre o
 * `FormModal` com o membro num `ComboBox` (a comunidade pode ter muitos
 * membros: digita e filtra). Sem ninguém a adicionar, o botão continua lá e
 * o Modal diz por quê. Adicionado, a seção recarrega e o foco vai para os
 * reservas.
 */
export function AddReserveButton({ tenant, tournament, candidates }: Props) {
  const t = useTranslations("Team.addReserve");
  const router = useRouter();
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <Button
        ref={trigger}
        kind="tertiary"
        size="sm"
        renderIcon={Add}
        aria-label={t("open")}
        onClick={() => setOpen(true)}
      >
        {t("short")}
      </Button>
      {open && (
        <AddReserveModal
          tenant={tenant}
          tournament={tournament}
          candidates={candidates}
          trigger={trigger}
          onClose={() => setOpen(false)}
          onDone={() => {
            setOpen(false);
            router.refresh();
            focusIfLost(RESERVES_ID);
          }}
        />
      )}
    </>
  );
}

/** O Modal aberto: um a cada abertura, para começar sem escolha nem erro. */
function AddReserveModal({
  tenant,
  tournament,
  candidates,
  trigger,
  onClose,
  onDone,
}: Props & {
  trigger: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  onDone: () => void;
}) {
  const t = useTranslations("Team.addReserve");
  const { run, pending, error } = useApiAction();
  const [chosen, setChosen] = useState<ReserveCandidate | null>(null);
  const label = (c: ReserveCandidate | null) =>
    c ? (c.dropped ? t("dropped", { name: c.nickname }) : c.nickname) : "";

  return (
    <FormModal
      title={t("title")}
      submitLabel={t("submit")}
      pending={pending}
      submitDisabled={chosen === null}
      error={error}
      returnFocusTo={trigger}
      onClose={onClose}
      onSubmit={() =>
        chosen &&
        run(
          () =>
            api.POST(
              "/tenants/{slug}/tournaments/{tournament}/teams/reserves",
              {
                params: { path: { slug: tenant, tournament } },
                body: { user_id: chosen.userId },
              },
            ),
          onDone,
        )
      }
    >
      {candidates.length === 0 ? (
        <p>{t("none")}</p>
      ) : (
        <ComboBox<ReserveCandidate>
          titleText={t("member")}
          autoAlign
          items={candidates}
          itemToString={label}
          selectedItem={chosen}
          onChange={({ selectedItem }) => setChosen(selectedItem ?? null)}
          shouldFilterItem={({ item, inputValue }) =>
            label(item)
              .toLocaleLowerCase()
              .includes((inputValue ?? "").toLocaleLowerCase())
          }
        />
      )}
    </FormModal>
  );
}
