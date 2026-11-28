import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Accordion } from "@/shared/ui/accordion";
import { MatchEventRow } from "./match-event-row";
import styles from "./match-log.module.scss";
import { VetoEventRow } from "./veto-event-row";

type Schemas = components["schemas"];

type Props = {
  /** Os eventos da série (a sala de veto não tem). */
  events?: Schemas["MatchEvent"][];
  veto: Schemas["VetoView"] | null;
  names: { a: string; b: string };
};

type Entry =
  | { source: "match"; event: Schemas["MatchEvent"]; index: number }
  | { source: "veto"; event: Schemas["VetoEvent"]; index: number };

/**
 * O bloco fechado "Registro", só para a organização (na sala de veto, para a
 * gestão): tudo o que aconteceu na série e no veto, numa lista só, do mais
 * antigo. Cada passo da página já mostra o que é dele a quem joga; aqui fica o
 * registro completo. Sem nenhum evento, nada.
 */
export function MatchLog({ events = [], veto, names }: Props) {
  const t = useTranslations("Match.history");
  const entries = merged(events, veto?.history ?? []);
  if (entries.length === 0) return null;

  return (
    <Accordion title={t("title")}>
      <ol className={styles.events}>
        {entries.map((entry) =>
          entry.source === "match" ? (
            <MatchEventRow key={`m${entry.index}`} event={entry.event} />
          ) : (
            veto && (
              <VetoEventRow
                key={`v${entry.index}`}
                event={entry.event}
                veto={veto}
                names={names}
              />
            )
          ),
        )}
      </ol>
    </Accordion>
  );
}

/**
 * As duas listas (cada uma já do mais antigo) numa só, pelo `at`. No empate,
 * a da série vem antes: o mesmo instante é a mesma transação, e nela é o
 * evento da série que causa o do veto (a partida confirmada começa o veto da
 * seguinte, "A partida 2 começou"). Os eventos não mudam de ordem nem somem:
 * o índice na lista de origem é uma chave estável.
 */
function merged(
  events: Schemas["MatchEvent"][],
  vetoEvents: Schemas["VetoEvent"][],
): Entry[] {
  const out: Entry[] = [];
  let m = 0;
  let v = 0;
  while (m < events.length || v < vetoEvents.length) {
    const takeMatch =
      v >= vetoEvents.length ||
      (m < events.length &&
        Date.parse(events[m].at) <= Date.parse(vetoEvents[v].at));
    if (takeMatch) {
      out.push({ source: "match", event: events[m], index: m });
      m++;
    } else {
      out.push({ source: "veto", event: vetoEvents[v], index: v });
      v++;
    }
  }
  return out;
}
