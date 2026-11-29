"use client";

import { useTranslations } from "next-intl";

import { isEvenSeries } from "@/features/tournaments/lib/format";
import { SelectItem } from "@/shared/ui/carbon/select";
import { Select } from "@/shared/ui/select";

/** O teto da API (`veto_rooms/create.rs`): um mapa por partida no maior pool. */
const MAX_BEST_OF = 32;

type Props = {
  bestOf: number;
  /** Com veto de mapas, cada partida precisa de um mapa do pool. */
  mapVeto: boolean;
  /** Os mapas do pool de agora. */
  pool: number;
  /** Os mapas ativos: o maior pool que dá para montar. */
  maps: number;
  onChange: (bestOf: number) => void;
};

/**
 * O melhor de N da sala, pares inclusive (como no todos contra todos), até
 * quantas partidas cabem: com veto de mapas, uma por mapa ativo; sem ele, o
 * teto da API. Acima do pool de agora, o campo diz quantos mapas faltam (o
 * grupo Mapas abre no pool). Na série par com veto, a dica diz que só há bans.
 */
export function VetoRoomBestOfField({
  bestOf,
  mapVeto,
  pool,
  maps,
  onChange,
}: Props) {
  const t = useTranslations("VetoRoom.form");
  const tTournament = useTranslations("TournamentForm");
  const max = mapVeto ? Math.min(MAX_BEST_OF, Math.max(maps, 1)) : MAX_BEST_OF;
  const options = Array.from(
    { length: Math.max(max, bestOf) },
    (_, i) => i + 1,
  );
  return (
    <Select
      labelText={t("bestOf")}
      helperText={
        mapVeto && isEvenSeries(bestOf)
          ? t("evenHint", { count: bestOf })
          : undefined
      }
      name="bestOf"
      value={bestOf}
      problem={
        mapVeto && pool < bestOf
          ? tTournament("seriesPool", { games: bestOf, pool })
          : undefined
      }
      onChange={(e) => onChange(Number(e.target.value))}
    >
      {options.map((n) => (
        <SelectItem
          key={n}
          value={n}
          text={tTournament("bestOfOption", { count: n })}
        />
      ))}
    </Select>
  );
}
