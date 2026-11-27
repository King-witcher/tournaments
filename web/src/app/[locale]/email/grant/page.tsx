import { getTranslations } from "next-intl/server";

import { EmailLoginConfirm } from "@/features/auth/components/email-login-confirm";
import { Page } from "@/shared/ui/page";
import { PageHeader } from "@/shared/ui/page-header";

/**
 * O link que a administração manda para pôr um email na conta (`#token`):
 * entrar grava o email, com a senha nova opcional. Não exige login.
 */
export default async function EmailGrantPage() {
  const t = await getTranslations("Account.emailGrant");
  return (
    <Page>
      <PageHeader title={t("title")} meta={t("text")} />
      <EmailLoginConfirm grant />
    </Page>
  );
}
