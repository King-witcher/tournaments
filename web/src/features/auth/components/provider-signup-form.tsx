"use client";

import { useTranslations } from "next-intl";
import { useActionState, useState } from "react";

import { TermsCheckbox } from "@/features/legal/components/terms-checkbox";
import { callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiErrorMessage } from "@/shared/api/use-api-error-message";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { type FormResult, formError } from "@/shared/lib/form-result";
import { Form } from "@/shared/ui/carbon/form";
import { Layer } from "@/shared/ui/carbon/layer";
import { Stack } from "@/shared/ui/carbon/stack";
import { Tile } from "@/shared/ui/carbon/tile";
import { FormActions } from "@/shared/ui/form-actions";
import { FormError } from "@/shared/ui/form-error";
import { PageHeader } from "@/shared/ui/page-header";
import type { Provider } from "../lib/providers";

type Props = {
  provider: Provider;
  /** O que a entrada devolveu: o token que cria a conta e o nome que ela terá. */
  pending: components["schemas"]["ProviderSignupPending"];
  /** A conta nasceu (ou já existia): quem entrou. */
  onSignedIn: (signedIn: components["schemas"]["OAuthSignedIn"]) => void;
};

/**
 * O passo de quem entra pelo Discord ou pelo Google pela primeira vez, na
 * própria página de callback: a conta só nasce com os Termos de uso aceitos
 * (o botão do provedor é o mesmo para quem já tem conta, então o aceite não
 * cabe antes dele). Diz com que nome a conta fica, e "Cancelar" volta ao
 * início sem criar nada. O token vale 10 minutos; vencido, a API pede para
 * entrar de novo.
 */
export function ProviderSignupForm({ provider, pending, onSignedIn }: Props) {
  const t = useTranslations("Signup.provider");
  const errorMessage = useApiErrorMessage();
  const [accepted, setAccepted] = useState(false);
  const { ref, canSubmit } = useFormValidity();
  // Enquanto a página de destino carrega, o botão continua pendente.
  const [leaving, setLeaving] = useState(false);

  const [result, submit, sending] = useActionState<FormResult>(async () => {
    const outcome = await callApi(
      api.POST("/auth/signup/provider", {
        body: { signup_token: pending.signup_token, accept_terms: accepted },
      }),
    );
    if (!outcome.ok) {
      return { error: errorMessage(outcome.code, outcome.params) };
    }
    setLeaving(true);
    onSignedIn(outcome.data);
    return {};
  }, {});
  const general = formError(result);

  return (
    <Stack gap={7}>
      <PageHeader title={t("title")} />
      <Tile>
        <Layer>
          <Form ref={ref} action={submit}>
            <Stack gap={6}>
              <p>{t("text", { provider, name: pending.display_name })}</p>
              <TermsCheckbox checked={accepted} onChange={setAccepted} />
              {general && <FormError>{general}</FormError>}
              <FormActions
                submitLabel={t("submit")}
                pending={sending || leaving}
                disabled={!canSubmit}
                cancelHref="/"
              />
            </Stack>
          </Form>
        </Layer>
      </Tile>
    </Stack>
  );
}
