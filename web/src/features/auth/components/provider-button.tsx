"use client";

import { LogoDiscord, WarningAlt } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useId } from "react";

import { Button, type ButtonProps } from "@/shared/ui/button";
import { useProviderUnstable } from "../hooks/use-provider-unstable";
import type { Provider } from "../lib/providers";
import { GoogleLogo } from "./google-logo";
import styles from "./provider-button.module.scss";

const LOGO = { discord: LogoDiscord, google: GoogleLogo };

type Props = Omit<ButtonProps, "kind" | "renderIcon"> & { provider: Provider };

/**
 * O botão que leva ao provedor. Terciário: a outra forma de entrar, ao lado
 * do primário do formulário; o logo é o que a pessoa procura para reconhecer
 * o login de terceiros. Com o provedor instável (`useProviderUnstable`), um
 * alerta no botão e a frase embaixo; o botão continua ativo, porque o
 * provedor pode já ter voltado.
 */
export function ProviderButton({ provider, children, ...props }: Props) {
  const t = useTranslations("Auth");
  const unstable = useProviderUnstable(provider);
  const noteId = useId();

  return (
    <>
      <Button
        kind="tertiary"
        renderIcon={LOGO[provider]}
        aria-describedby={unstable ? noteId : undefined}
        {...props}
      >
        {unstable ? (
          <span className={styles.label}>
            <WarningAlt size={16} />
            {children}
          </span>
        ) : (
          children
        )}
      </Button>
      {unstable && (
        <p id={noteId} className={styles.note}>
          {t("discordUnstable")}
        </p>
      )}
    </>
  );
}
