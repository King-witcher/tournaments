"use client";

import { useTranslations } from "next-intl";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { ConfirmButton } from "@/shared/ui/confirm-button";

/** "Tirar banimento" na linha do IP, com a confirmação; feito, a lista recarrega. */
export function UnbanButton({ ip }: { ip: string }) {
  const t = useTranslations("Admin.scanners");
  const router = useRouter();
  const { run, pending, error } = useApiAction();
  return (
    <ActionWithNote error={error} align="end">
      <ConfirmButton
        size="sm"
        question={t("unbanQuestion", { ip })}
        pending={pending}
        onConfirm={() =>
          run(
            () => api.POST("/admin/scanners/unban", { body: { ip } }),
            () => router.refresh(),
          )
        }
      >
        {t("unban")}
      </ConfirmButton>
    </ActionWithNote>
  );
}
