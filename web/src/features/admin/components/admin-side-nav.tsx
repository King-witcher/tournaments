import { getTranslations } from "next-intl/server";

import { AppSideNav } from "@/shared/ui/app-side-nav";
import { AppSideNavLink } from "@/shared/ui/app-side-nav-link";
import { AppSideNavTitle } from "@/shared/ui/app-side-nav-title";
import { AdminSideNavSwitch } from "./admin-side-nav-switch";

/**
 * O menu lateral da administração, como o da conta: no topo "Administração"
 * e o nome do site; Feedback, Comunidades, Contas, Scanners e Auditoria. Vai dentro do
 * `AdminGate`.
 */
export async function AdminSideNav() {
  const [t, tNav, tAudit] = await Promise.all([
    getTranslations("Admin"),
    getTranslations("Nav"),
    getTranslations("Audit"),
  ]);
  return (
    <AdminSideNavSwitch>
      <AppSideNav
        label={t("nav")}
        header={<AppSideNavTitle kind={t("kind")} name={tNav("brand")} />}
      >
        <AppSideNavLink href="/admin/feedback" icon="feedback">
          {t("sections.feedback")}
        </AppSideNavLink>
        <AppSideNavLink href="/admin/tenants" icon="communities">
          {t("sections.tenants")}
        </AppSideNavLink>
        <AppSideNavLink href="/admin/accounts" icon="accounts">
          {t("sections.accounts")}
        </AppSideNavLink>
        <AppSideNavLink href="/admin/scanners" icon="security">
          {t("sections.scanners")}
        </AppSideNavLink>
        <AppSideNavLink href="/admin/audit" icon="history">
          {tAudit("title")}
        </AppSideNavLink>
      </AppSideNav>
    </AdminSideNavSwitch>
  );
}
