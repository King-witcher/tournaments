"use client";

import { useLocale, useTranslations } from "next-intl";
import { useActionState, useCallback, useEffect, useState } from "react";

import { FormAccordionItem } from "@/features/tournaments/components/form-accordion-item";
import { TournamentChampionFields } from "@/features/tournaments/components/tournament-champion-fields";
import { useValuesSummary } from "@/features/tournaments/hooks/use-values-summary";
import type { FieldErrors } from "@/features/tournaments/lib/form-errors";
import {
  defaultValues,
  type NoRepeatChoice,
  poolOf,
  type TournamentValues,
  teamSizeOf,
} from "@/features/tournaments/lib/form-values";
import { rememberedPool } from "@/features/tournaments/lib/remembered-pool";
import { defaultStage } from "@/features/tournaments/lib/stage-values";
import { useRouter } from "@/i18n/navigation";
import { callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiErrorMessage } from "@/shared/api/use-api-error-message";
import { ButtonLink } from "@/shared/ui/button-link";
import { Accordion } from "@/shared/ui/carbon/accordion";
import { Form } from "@/shared/ui/carbon/form";
import { SelectItem } from "@/shared/ui/carbon/select";
import { Stack } from "@/shared/ui/carbon/stack";
import { FormActions } from "@/shared/ui/form-actions";
import { FormError } from "@/shared/ui/form-error";
import { FormRow } from "@/shared/ui/form-row";
import { Notice } from "@/shared/ui/notice";
import { RadioGroup } from "@/shared/ui/radio-group";
import { Select } from "@/shared/ui/select";
import { VetoRoomBestOfField } from "./veto-room-best-of-field";
import { POOL_KEY, VetoRoomMapFields } from "./veto-room-map-fields";

type Schemas = components["schemas"];

const TEAM_SIZES = ["1", "2", "3", "4"];
const WHO_ACTS: Schemas["VetoRoomActors"][] = ["captain", "all"];
/** Na sala, a repetição só vale dentro da série. */
const REPEAT_CHOICES: NoRepeatChoice[] = ["off", "series"];
const NO_ERRORS: FieldErrors = {};

/** O erro que pede a conta: o teto de salas sem login e o limite por IP. */
const OFFERS_LOGIN = ["veto_room.anonymous_full", "veto_room.rate_limited"];

type Props = {
  /** Os mapas ativos (`GET /maps`). */
  maps: Schemas["Map"][];
  signedIn: boolean;
};

type Failure = { message: string; login: boolean };

/**
 * Criar uma sala: o modo, a série (melhor de N, pares inclusive) e, nos times,
 * quem age por eles à vista (muda quantos links a sala tem), e o resto (os
 * mesmos campos do formulário de torneio, e quem começa) em dois grupos
 * fechados, com o resumo no título. Série que pede mais mapas que o pool abre
 * o grupo Mapas. Criada, a pessoa vai para a página de gestão, com os links.
 */
export function NewVetoRoomForm({ maps, signedIn }: Props) {
  const t = useTranslations("VetoRoom.form");
  const tTournament = useTranslations("TournamentForm");
  const tAuth = useTranslations("Auth");
  const locale = useLocale();
  const router = useRouter();
  const errorMessage = useApiErrorMessage();
  const summary = useValuesSummary();
  const [values, setValues] = useState<TournamentValues>(() => ({
    ...defaultValues(locale as Schemas["Locale"]),
    // Uma série só, numa fase de todos contra todos: a que aceita séries
    // pares. O melhor de N vale para ela inteira.
    stages: [
      {
        ...defaultStage(),
        format: "round_robin",
        finalsBestOf: 3,
      },
    ],
  }));
  const [open, setOpen] = useState({ maps: false, champions: false });
  const [whoStarts, setWhoStarts] = useState<Schemas["VetoRoomStart"]>("draw");
  const [whoActs, setWhoActs] = useState<Schemas["VetoRoomActors"]>("captain");
  // Estável: os blocos do formulário de torneio são `memo`.
  const onChange = useCallback(
    (patch: Partial<TournamentValues>) =>
      setValues((v) => ({ ...v, ...patch })),
    [],
  );

  // Só no navegador: o servidor desenha o padrão, e o resumo não pode divergir.
  useEffect(() => {
    const active = maps.map((m) => m.slug);
    const pool = rememberedPool(POOL_KEY, active);
    if (pool) setValues((v) => ({ ...v, mapPool: pool }));
  }, [maps]);

  const pool = poolOf(values, maps);
  const bestOf = values.stages[0].bestOf;
  const mapVeto = values.mapMode === "veto";
  const poolTooSmall = mapVeto && pool.length < bestOf;
  const noPhases = values.mapMode === "off" && !values.championPhase;
  const teams = teamSizeOf(values) > 1;

  const [failure, submit, pending] = useActionState<Failure | undefined>(
    async () => {
      const outcome = await callApi(
        api.POST("/veto-rooms", {
          body: {
            team_size: teamSizeOf(values),
            best_of: bestOf,
            who_starts: whoStarts,
            who_acts: whoActs,
            veto: {
              map_mode: values.mapMode,
              order: values.vetoOrder,
              map_pool: mapVeto ? pool : undefined,
              champion_phase: values.championPhase,
              pick_order: values.pickOrder,
              step_seconds: values.vetoSeconds,
              team_pick_seconds: values.teamPickSeconds,
            },
            champion_rules: {
              bans_per_series: values.bansPerSeries,
              mirror: values.mirror,
              same_team: values.sameTeam,
              no_repeat: values.noRepeat === "off" ? null : values.noRepeatWho,
            },
          },
        }),
      );
      if (outcome.ok) {
        router.push(`/veto/${outcome.data.token}`);
        return undefined;
      }
      return {
        message: errorMessage(outcome.code, outcome.params),
        login: !signedIn && OFFERS_LOGIN.includes(outcome.code),
      };
    },
    undefined,
  );

  return (
    <Form action={submit}>
      <Stack gap={7}>
        <Stack gap={6}>
          <RadioGroup
            legendText={t("mode")}
            name="teamSize"
            orientation="horizontal"
            value={String(teamSizeOf(values))}
            options={TEAM_SIZES.map((size) => ({
              value: size,
              label:
                size === "1" ? t("duel") : t("teams", { size: Number(size) }),
            }))}
            onChange={(size) =>
              onChange({
                mode: size === "1" ? "duel" : "tdm",
                teamSize: Number(size),
              })
            }
          />
          <FormRow columns={2}>
            <VetoRoomBestOfField
              bestOf={bestOf}
              mapVeto={mapVeto}
              pool={pool.length}
              maps={maps.length}
              onChange={(n) =>
                onChange({
                  stages: [{ ...values.stages[0], bestOf: n, finalsBestOf: n }],
                })
              }
            />
          </FormRow>
          {teams && (
            <Select
              labelText={t("whoActs")}
              helperText={t(`whoActsHints.${whoActs}`)}
              name="whoActs"
              value={whoActs}
              onChange={(e) =>
                setWhoActs(e.target.value as Schemas["VetoRoomActors"])
              }
            >
              {WHO_ACTS.map((value) => (
                <SelectItem
                  key={value}
                  value={value}
                  text={t(`whoActsOptions.${value}`)}
                />
              ))}
            </Select>
          )}
        </Stack>
        <Accordion>
          {/* Mapas antes de Campeões: a ordem em que a sala os decide. */}
          <FormAccordionItem
            title={tTournament("veto.title")}
            summary={[
              summary.veto(values, maps),
              whoStarts === "a" && t("whoStartsSummary"),
            ]
              .filter(Boolean)
              .join(" · ")}
            group="maps"
            open={open.maps || poolTooSmall}
            onToggle={(next) => setOpen((o) => ({ ...o, maps: next }))}
          >
            <VetoRoomMapFields
              values={values}
              onChange={onChange}
              whoStarts={whoStarts}
              onWhoStarts={setWhoStarts}
              maps={maps}
            />
          </FormAccordionItem>
          <FormAccordionItem
            title={tTournament("champions")}
            summary={summary.champions(values)}
            group="champions"
            open={open.champions}
            onToggle={(next) => setOpen((o) => ({ ...o, champions: next }))}
          >
            <TournamentChampionFields
              values={values}
              onChange={onChange}
              errors={NO_ERRORS}
              readOnly={false}
              repeatChoices={REPEAT_CHOICES}
            />
          </FormAccordionItem>
        </Accordion>
        {noPhases && <FormError>{t("noPhases")}</FormError>}
        {failure &&
          (failure.login ? (
            <Notice
              kind="warning"
              action={
                <ButtonLink
                  href={{ pathname: "/login", query: { return_to: "/veto" } }}
                  kind="tertiary"
                  size="sm"
                >
                  {tAuth("login")}
                </ButtonLink>
              }
            >
              {failure.message}
            </Notice>
          ) : (
            <FormError>{failure.message}</FormError>
          ))}
        <FormActions
          submitLabel={t("submit")}
          pending={pending}
          disabled={poolTooSmall || noPhases}
        />
      </Stack>
    </Form>
  );
}
