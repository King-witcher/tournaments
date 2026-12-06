import type { Messages } from "@/i18n/namespaces";

/** O rótulo de um campo em `Audit.fields`. */
export type FieldLabel = keyof Messages["Audit"]["fields"];

/**
 * Como o valor de um campo é mostrado: com a tradução que os formulários já
 * usam (`role`, `mapMode`...), como data (`date`), sim ou não (`boolean`) ou
 * como veio (`plain`, o padrão). Pessoa (`person`, o capitão) sai pelo
 * nome de agora, que a página traz (`AuditPage.people`). A formação
 * (`teams`) e a ordem da chave (`team_ids`) têm texto próprio
 * (`useTeamText`).
 */
export type FieldValue =
  | "plain"
  | "boolean"
  | "date"
  | "mode"
  | "role"
  | "admission"
  | "teamSize"
  | "contest"
  | "seconds"
  | "bans"
  | "mapMode"
  | "vetoOrder"
  | "pickOrder"
  | "noRepeat"
  | "noRepeatWho"
  | "teamActor"
  | "teamPicker"
  | "locale"
  | "map"
  | "seriesResult"
  | "person";

type Field = { label: FieldLabel; value?: FieldValue };

/**
 * Os campos de `changes` pelo caminho (o nome no JSON do DTO de escrita, com
 * ponto no objeto aninhado): a comunidade (`UpdateTenant` e as imagens), a
 * conta (`UpdateMe` e a foto), o membro (papel, apelido), o rating
 * (`RatingSettings`), o torneio (`UpdateTournament` e a capa), o Discord,
 * a série e os times. O que não
 * está aqui cai no rótulo do objeto de cima (`veto.*` em "Mapas") ou em
 * "Outra configuração", nunca no nome cru.
 */
const FIELDS: Record<string, Field> = {
  name: { label: "name" },
  slug: { label: "slug" },
  description: { label: "description" },
  logo: { label: "logo" },
  cover: { label: "cover" },
  display_name: { label: "displayName" },
  avatar: { label: "avatar" },
  role: { label: "role", value: "role" },
  nickname: { label: "nickname" },
  initial: { label: "initial" },
  k_max: { label: "kMax" },
  k_min: { label: "kMin" },
  k_decay: { label: "kDecay" },
  starts_at: { label: "startsAt", value: "date" },
  mode: { label: "mode", value: "mode" },
  team_size: { label: "teamSize", value: "teamSize" },
  max_participants: { label: "maxParticipants" },
  admission: { label: "admission", value: "admission" },
  check_in: { label: "checkIn", value: "boolean" },
  reserve_signup: { label: "reserveSignup", value: "boolean" },
  contest_minutes: { label: "contestMinutes", value: "contest" },
  counts_for_rating: { label: "countsForRating", value: "boolean" },
  screenshots_required: { label: "screenshotsRequired", value: "boolean" },
  rules: { label: "rules" },
  stages: { label: "stages" },
  champion_rules: { label: "championRules" },
  "champion_rules.bans_per_series": { label: "bansPerSeries", value: "bans" },
  "champion_rules.mirror": { label: "mirror", value: "boolean" },
  "champion_rules.same_team": { label: "sameTeam", value: "boolean" },
  "champion_rules.no_repeat": { label: "noRepeat" },
  "champion_rules.no_repeat.scope": { label: "noRepeat", value: "noRepeat" },
  "champion_rules.no_repeat.who": {
    label: "noRepeatWho",
    value: "noRepeatWho",
  },
  team_rules: { label: "teamRules" },
  "team_rules.veto": { label: "teamVeto", value: "teamActor" },
  "team_rules.ban": { label: "teamBan", value: "teamActor" },
  "team_rules.pick": { label: "teamPick", value: "teamPicker" },
  "team_rules.report": { label: "teamReport", value: "teamActor" },
  veto: { label: "veto" },
  "veto.champion_phase": { label: "championPhase", value: "boolean" },
  "veto.map_mode": { label: "mapMode", value: "mapMode" },
  "veto.map_pool": { label: "mapPool" },
  "veto.order": { label: "vetoOrder", value: "vetoOrder" },
  "veto.pick_order": { label: "pickOrder", value: "pickOrder" },
  "veto.step_seconds": { label: "stepSeconds", value: "seconds" },
  "veto.team_pick_seconds": { label: "teamPickSeconds", value: "seconds" },
  // Os avisos do Discord (`PutDiscord`, sem o endereço).
  events: { label: "events" },
  locale: { label: "locale", value: "locale" },
  mention_players: { label: "mentionPlayers", value: "boolean" },
  // O mapa lançado ou corrigido pela organização (`GameInput`) e a série.
  map: { label: "map", value: "map" },
  a_frags: { label: "aFrags" },
  b_frags: { label: "bFrags" },
  // O campeão corrigido: no duelo, `champions.a`; nos times,
  // `champions.a.<jogador>`, com o apelido no valor.
  "champions.a": { label: "championA" },
  "champions.b": { label: "championB" },
  result: { label: "result", value: "seriesResult" },
  // Os times: a formação, a ordem da chave e o time.
  teams: { label: "teams" },
  team_ids: { label: "teamIds" },
  captain: { label: "captain", value: "person" },
};

/**
 * O campo de um caminho: o próprio, ou o do objeto mais perto acima dele
 * (o valor de um campo que só o de cima conhece sai como veio), ou o
 * genérico.
 */
export function fieldOf(path: string): Field {
  const own = FIELDS[path];
  if (own) return own;
  const parts = path.split(".");
  for (let end = parts.length - 1; end > 0; end--) {
    const parent = FIELDS[parts.slice(0, end).join(".")];
    if (parent) return { label: parent.label };
  }
  return { label: "other" };
}

const ORDER = Object.keys(FIELDS);

/**
 * Para pôr as mudanças na ordem dos formulários (o jsonb devolve as chaves
 * pelo tamanho): a posição do campo, ou a do objeto de cima; o que não se
 * conhece vai para o fim.
 */
export function fieldRank(path: string) {
  const parts = path.split(".");
  for (let end = parts.length; end > 0; end--) {
    const at = ORDER.indexOf(parts.slice(0, end).join("."));
    if (at >= 0) return at;
  }
  return ORDER.length;
}
