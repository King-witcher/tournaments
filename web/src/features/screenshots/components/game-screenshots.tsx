import { getTranslations } from "next-intl/server";

import { shownNickname } from "@/features/members/lib/nickname";
import { cn } from "@/shared/lib/cn";
import { loadMatchScreenshots } from "../server";
import { AttachScreenshot } from "./attach-screenshot";
import styles from "./game-screenshots.module.scss";
import { RemoveScreenshotButton } from "./remove-screenshot-button";
import { ScreenshotGallery } from "./screenshot-gallery";

type Props = {
  /** A partida (o `MatchTarget` da página). */
  target: { tenant: string; slug: string; matchKey: string };
  number: number;
  /** Quem vê vai enviar este mapa: com screenshot obrigatório, diz isso no anexo. */
  reporting?: boolean;
  /** Para onde vai o foco quando o controle usado some (a linha do mapa). */
  focusId: string;
  className?: string;
};

/**
 * Os screenshots de um mapa: a galeria (`ScreenshotGallery`: um grande, as
 * miniaturas dos outros e o Modal que amplia), com quem anexou e "Remover"
 * para quem pode, e "Anexar screenshot" enquanto cabe mais um. Some quando
 * esta API não tem screenshots, ou o mapa não tem screenshot nem como anexar.
 * Os mapas da página leem do mesmo pedido (`loadMatchScreenshots`).
 */
export async function GameScreenshots({
  target,
  number,
  reporting = false,
  focusId,
  className,
}: Props) {
  const [all, tMember] = await Promise.all([
    loadMatchScreenshots(target.tenant, target.slug, target.matchKey),
    getTranslations("Member"),
  ]);
  const game = all?.enabled
    ? all.games.find((g) => g.number === number)
    : undefined;
  if (!all || !game || (game.screenshots.length === 0 && !game.can_attach)) {
    return null;
  }
  const screenshotTarget = { ...target, number };
  const screenshots = game.screenshots.map((screenshot, i) => ({
    id: screenshot.id,
    url: screenshot.url,
    author: screenshot.uploaded_by
      ? shownNickname(
          screenshot.uploaded_by.nickname,
          tMember("deletedAccount"),
        )
      : undefined,
    remove: screenshot.can_remove ? (
      <RemoveScreenshotButton
        target={screenshotTarget}
        screenshotId={screenshot.id}
        index={i + 1}
        focusId={focusId}
      />
    ) : undefined,
  }));

  return (
    <div className={cn(styles.screenshots, className)}>
      {screenshots.length > 0 && (
        <ScreenshotGallery screenshots={screenshots} number={number} />
      )}
      {game.can_attach && (
        <AttachScreenshot
          target={screenshotTarget}
          maxBytes={all.max_bytes}
          required={reporting && all.required}
          focusId={focusId}
        />
      )}
    </div>
  );
}
