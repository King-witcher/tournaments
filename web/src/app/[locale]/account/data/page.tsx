import { getTranslations } from "next-intl/server";

import { AccountColumns } from "@/features/auth/components/account-columns";
import { DataExportSection } from "@/features/data-export/components/data-export-section";
import { PageHeader } from "@/shared/ui/page-header";

/**
 * Seus dados: a cópia de tudo o que o site guarda sobre a conta, baixada na
 * hora. A Política de privacidade aponta para cá ("Seus direitos").
 */
export default async function AccountDataPage() {
  const t = await getTranslations("DataExport");
  return (
    <>
      <PageHeader title={t("title")} />
      <AccountColumns start={<DataExportSection />} end={null} />
    </>
  );
}
