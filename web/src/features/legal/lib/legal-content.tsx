import type { getTranslations } from "next-intl/server";
import type { ReactNode } from "react";

import {
  CONTACT_EMAIL,
  LEGAL_OWNER,
  type LegalDocId,
  MIN_AGE,
} from "./legal-docs";

/** O tradutor do namespace `Legal`, do idioma da página ou do PDF. */
export type LegalT = Awaited<ReturnType<typeof getTranslations<"Legal">>>;

type Key = Parameters<LegalT["rich"]>[0];

/**
 * Como cada meio desenha o que o texto marca: a página usa os componentes do
 * Carbon, e o PDF, os do react-pdf.
 */
export type LegalMarks = {
  /** O rótulo no começo de um item (`<b>`). */
  strong: (chunks: ReactNode) => ReactNode;
  /** Link para uma página do site, pelo caminho sem idioma. */
  link: (href: `/${string}`, chunks: ReactNode) => ReactNode;
  /** O email de contato. */
  mail: (address: string) => ReactNode;
};

/** Um parágrafo ou uma lista; `id` é a chave do texto (a primeira, na lista). */
export type LegalBlock =
  | { id: string; kind: "text"; text: ReactNode }
  | { id: string; kind: "list"; items: { id: string; text: ReactNode }[] };

export type LegalSection = { id: string; title: string; blocks: LegalBlock[] };

/** Um documento pronto para desenhar, igual na página e no PDF. */
export type LegalContent = {
  title: string;
  intro: LegalBlock[];
  sections: LegalSection[];
};

/**
 * O documento `doc` com os textos de `t` (`messages/<idioma>/Legal.json`): a
 * estrutura (seções, parágrafos e listas) fica aqui, uma vez, e a página
 * (`LegalDocument`) e o PDF (`LegalPdf`) só a desenham. Parágrafo novo: a
 * chave nos três idiomas e uma linha aqui.
 */
export function legalContent(
  doc: LegalDocId,
  t: LegalT,
  marks: LegalMarks,
): LegalContent {
  const text = (key: Key) =>
    t.rich(key, {
      owner: LEGAL_OWNER,
      age: MIN_AGE,
      b: marks.strong,
      terms: (chunks) => marks.link("/terms", chunks),
      privacy: (chunks) => marks.link("/privacy", chunks),
      account: (chunks) => marks.link("/account", chunks),
      logins: (chunks) => marks.link("/account/logins", chunks),
      sessions: (chunks) => marks.link("/account/sessions", chunks),
      activity: (chunks) => marks.link("/account/activity", chunks),
      data: (chunks) => marks.link("/account/data", chunks),
      mail: () => marks.mail(CONTACT_EMAIL),
    });
  const p = (key: Key): LegalBlock => ({
    id: key,
    kind: "text",
    text: text(key),
  });
  const ul = (...keys: Key[]): LegalBlock => ({
    id: keys[0],
    kind: "list",
    items: keys.map((key) => ({ id: key, text: text(key) })),
  });
  const section = (
    id: string,
    title: string,
    ...blocks: LegalBlock[]
  ): LegalSection => ({ id, title, blocks });

  if (doc === "terms") {
    return {
      title: t("terms.title"),
      intro: [p("terms.intro.what"), p("terms.intro.agree")],
      sections: [
        section(
          "account",
          t("terms.account.title"),
          ul(
            "terms.account.age",
            "terms.account.personal",
            "terms.account.care",
            "terms.account.leave",
          ),
        ),
        section(
          "conduct",
          t("terms.conduct.title"),
          ul(
            "terms.conduct.cheat",
            "terms.conduct.harass",
            "terms.conduct.content",
            "terms.conduct.attack",
          ),
        ),
        section(
          "content",
          t("terms.content.title"),
          p("terms.content.yours"),
          p("terms.content.rights"),
        ),
        section(
          "communities",
          t("terms.communities.title"),
          p("terms.communities.organizers"),
          p("terms.communities.money"),
        ),
        section(
          "moderation",
          t("terms.moderation.title"),
          p("terms.moderation.remove"),
          p("terms.moderation.report"),
        ),
        section(
          "warranty",
          t("terms.warranty.title"),
          p("terms.warranty.free"),
          p("terms.warranty.liability"),
        ),
        section("quake", t("terms.quake.title"), p("terms.quake.text")),
        section(
          "changes",
          t("terms.changes.title"),
          p("terms.changes.notice"),
          p("terms.changes.law"),
        ),
      ],
    };
  }
  return {
    title: t("privacy.title"),
    intro: [p("privacy.intro.what"), p("privacy.intro.who")],
    sections: [
      section(
        "never",
        t("privacy.never.title"),
        ul(
          "privacy.never.sell",
          "privacy.never.ads",
          "privacy.never.mail",
          "privacy.never.email",
        ),
      ),
      section(
        "stored",
        t("privacy.stored.title"),
        ul(
          "privacy.stored.account",
          "privacy.stored.logins",
          "privacy.stored.play",
          "privacy.stored.uploads",
          "privacy.stored.security",
          "privacy.stored.push",
        ),
        p("privacy.stored.basis"),
      ),
      section(
        "seen",
        t("privacy.seen.title"),
        ul(
          "privacy.seen.members",
          "privacy.seen.links",
          "privacy.seen.organizers",
          "privacy.seen.discord",
          "privacy.seen.admin",
        ),
      ),
      section(
        "browser",
        t("privacy.browser.title"),
        p("privacy.browser.cookies"),
        p("privacy.browser.storage"),
      ),
      section(
        "services",
        t("privacy.services.title"),
        p("privacy.services.why"),
        ul(
          "privacy.services.hosting",
          "privacy.services.email",
          "privacy.services.providers",
          "privacy.services.push",
        ),
        p("privacy.services.abroad"),
      ),
      section(
        "time",
        t("privacy.time.title"),
        ul(
          "privacy.time.account",
          "privacy.time.deleted",
          "privacy.time.activity",
          "privacy.time.temporary",
          "privacy.time.images",
        ),
      ),
      section(
        "rights",
        t("privacy.rights.title"),
        ul(
          "privacy.rights.see",
          "privacy.rights.download",
          "privacy.rights.delete",
          "privacy.rights.ask",
        ),
        p("privacy.rights.anpd"),
      ),
      section("minors", t("privacy.minors.title"), p("privacy.minors.text")),
      section("changes", t("privacy.changes.title"), p("privacy.changes.text")),
    ],
  };
}
