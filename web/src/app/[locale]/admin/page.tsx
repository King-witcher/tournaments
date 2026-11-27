import { getLocale } from "next-intl/server";

import { redirect } from "@/i18n/navigation";

/** O início da administração é o feedback. */
export default async function AdminPage() {
  redirect({ href: "/admin/feedback", locale: await getLocale() });
}
