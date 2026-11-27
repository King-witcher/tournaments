import { getTranslations } from "next-intl/server";
import type { ReactNode } from "react";

import type { components } from "@/shared/api/schema";
import { Link } from "@/shared/ui/link";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { StructuredList } from "@/shared/ui/structured-list";

type Props = { feedback: components["schemas"]["FeedbackDetail"] };

/**
 * O contexto do envio em pares rótulo e valor: quem mandou e a comunidade,
 * com link para elas nas listas da administração (as páginas da comunidade e
 * da pessoa só abrem para quem é membro: o superadmin cairia no "não
 * encontrado"), a página (texto: abrir seria o mesmo caso), o torneio, o
 * idioma, o navegador, a janela, o tema e quando chegou.
 */
export async function FeedbackContext({ feedback: f }: Props) {
  const [t, tLocales] = await Promise.all([
    getTranslations("Admin"),
    getTranslations("Locales"),
  ]);
  const c = f.context;
  const author = f.author;
  const name = author?.display_name || t("deletedAccount");
  const tenant = c.tenant;
  const field = (key: string, value: ReactNode) => ({
    key,
    cells: [
      t(`feedback.detail.fields.${key}` as "feedback.detail.fields.page"),
      value,
    ],
  });
  const size =
    c.viewport_width && c.viewport_height
      ? t("feedback.detail.window", {
          width: c.viewport_width,
          height: c.viewport_height,
        })
      : t("feedback.detail.unknown");

  const rows = [
    field(
      "author",
      author ? (
        <Link inline href={`/admin/accounts?q=${author.user_id}`}>
          {name}
        </Link>
      ) : (
        name
      ),
    ),
    field("page", c.path),
    ...(tenant
      ? [
          field(
            "community",
            <Link inline href={`/admin/tenants?q=${tenant.slug}`}>
              {tenant.name}
            </Link>,
          ),
        ]
      : []),
    ...(tenant && c.tournament
      ? [field("tournament", `${c.tournament.name} (${c.tournament.slug})`)]
      : []),
    field("locale", tLocales(c.locale)),
    field("browser", c.user_agent || t("feedback.detail.unknown")),
    field("window", size),
    field("theme", t(`feedback.detail.themes.${c.theme}`)),
    field("sent", <LocalDateTime value={f.created_at} />),
  ];
  return <StructuredList label={t("feedback.detail.context")} rows={rows} />;
}
