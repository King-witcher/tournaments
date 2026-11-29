"use client";

import { useTranslations } from "next-intl";
import { memo } from "react";

import { MapPoolField } from "@/features/tournaments/components/map-pool-field";
import { SecondsSelect } from "@/features/tournaments/components/seconds-select";
import { TournamentVetoOrderField } from "@/features/tournaments/components/tournament-veto-order-field";
import {
  draftHasSteps,
  isTdm,
  onlyEvenSeries,
  STEP_SECONDS,
  stepSecondsGroup,
  type TournamentValues,
} from "@/features/tournaments/lib/form-values";
import { sameValues } from "@/features/tournaments/lib/same-values";
import type { components } from "@/shared/api/schema";
import { FormRow } from "@/shared/ui/form-row";
import { RadioGroup } from "@/shared/ui/radio-group";
import { RadioTileGroup } from "@/shared/ui/radio-tile-group";

type Start = components["schemas"]["VetoRoomStart"];

const MAP_MODES = ["veto", "off"] as const;
const WHO_STARTS: Start[] = ["draw", "a"];

/** O pool lembrado desta tela: nenhuma comunidade usa este endereço (`veto` é reservado). */
export const POOL_KEY = "veto";

/** Os campos do formulário que o bloco lê. */
const KEYS = [
  "mode",
  "teamSize",
  "mapMode",
  "vetoOrder",
  "mapPool",
  "stages",
  "vetoSeconds",
  "championPhase",
  "pickOrder",
  "bansPerSeries",
] as const;

type Props = {
  values: Pick<TournamentValues, (typeof KEYS)[number]>;
  onChange: (patch: Partial<TournamentValues>) => void;
  whoStarts: Start;
  onWhoStarts: (whoStarts: Start) => void;
  maps: components["schemas"]["Map"][];
};

/**
 * O grupo Mapas da sala: veto de mapas ou só o draft (em tiles, cada um com o
 * que faz; na série par, o veto só tem bans), quem começa e, com veto, a ordem
 * (fora da série par, que não tem picks), o pool e o tempo de cada passo.
 */
export const VetoRoomMapFields = memo(function VetoRoomMapFields({
  values,
  onChange,
  whoStarts,
  onWhoStarts,
  maps,
}: Props) {
  const t = useTranslations("VetoRoom.form");
  const tVeto = useTranslations("TournamentForm.veto");
  const hints = isTdm(values) ? "mapModeHintTdm" : "mapModeHint";
  const even = onlyEvenSeries(values);
  const veto = values.mapMode === "veto";
  return (
    <>
      <RadioTileGroup
        legend={tVeto("mapMode")}
        name="mapMode"
        value={values.mapMode as (typeof MAP_MODES)[number]}
        columns={2}
        options={MAP_MODES.map((value) => ({
          value,
          content: tVeto(`mapModes.${value}`),
          description:
            value === "off"
              ? t("mapModeOffHint")
              : even
                ? tVeto(`${hints}.vetoEven`, {
                    games: values.stages[0].bestOf,
                  })
                : tVeto(`${hints}.veto`),
        }))}
        onChange={(mapMode) => onChange({ mapMode })}
      />
      <RadioGroup
        legendText={t("whoStarts")}
        name="whoStarts"
        orientation="horizontal"
        value={whoStarts}
        options={WHO_STARTS.map((value) => ({
          value,
          label: t(`whoStartsOptions.${value}`),
        }))}
        onChange={onWhoStarts}
      />
      {veto && !even && (
        <TournamentVetoOrderField
          values={values}
          onChange={onChange}
          maps={maps}
          readOnly={false}
        />
      )}
      {veto && (
        <MapPoolField
          tenant={POOL_KEY}
          values={values}
          onChange={onChange}
          error={undefined}
          maps={maps}
          readOnly={false}
        />
      )}
      {stepSecondsGroup(values) === "maps" && (
        <FormRow columns={2}>
          <SecondsSelect
            labelText={tVeto("seconds")}
            helperText={tVeto(
              draftHasSteps(values) ? "secondsHintDraft" : "secondsHint",
            )}
            name="vetoSeconds"
            options={STEP_SECONDS}
            value={values.vetoSeconds}
            readOnly={false}
            onChange={(vetoSeconds) => onChange({ vetoSeconds })}
          />
        </FormRow>
      )}
    </>
  );
}, sameValues(KEYS));
