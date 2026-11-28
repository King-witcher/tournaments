"use client";

import { Music, MusicRemove, VolumeMute, VolumeUp } from "@carbon/icons-react";
import { useTranslations } from "next-intl";

import { useAudioRunning } from "@/shared/hooks/use-audio-running";
import { useStoredSwitch } from "@/shared/hooks/use-stored-switch";
import { unlockAudio } from "@/shared/lib/audio";
import { Button } from "@/shared/ui/button";
import { IconButton } from "@/shared/ui/icon-button";
import { vetoMusic, vetoSound } from "../lib/veto-sound-preference";

/**
 * Liga e desliga os sons do veto neste navegador, no cabeçalho da série e da
 * sala, e, com eles ligados, a música à parte (quem quer ouvir a vez sem a
 * música). O ícone mostra o estado; o nome, o que o clique faz. Com os sons
 * ligados e o navegador esperando um gesto (a página aberta direto ou
 * recarregada), "Ativar o som" mostra que nada toca até o primeiro clique;
 * qualquer clique ou tecla na página também serve, e o botão some.
 */
export function VetoSoundToggle() {
  const t = useTranslations("Match.veto.sound");
  const [enabled, setEnabled] = useStoredSwitch(vetoSound);
  const [music, setMusic] = useStoredSwitch(vetoMusic);
  const running = useAudioRunning();
  return (
    <>
      {enabled && !running && (
        <Button kind="tertiary" renderIcon={VolumeUp} onClick={unlockAudio}>
          {t("unlock")}
        </Button>
      )}
      {enabled && (
        <IconButton
          label={music ? t("muteMusic") : t("unmuteMusic")}
          onClick={() => setMusic(!music)}
        >
          {music ? <Music /> : <MusicRemove />}
        </IconButton>
      )}
      <IconButton
        label={enabled ? t("mute") : t("unmute")}
        onClick={() => setEnabled(!enabled)}
      >
        {enabled ? <VolumeUp /> : <VolumeMute />}
      </IconButton>
    </>
  );
}
