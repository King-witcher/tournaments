import type { FilterItem } from "../components/audit-filters";
import type { LoadedAudit } from "../server";

/**
 * As pessoas do filtro da comunidade e do torneio: os membros, pelo apelido,
 * em ordem; a pessoa filtrada que já saiu entra com o nome dela nos eventos.
 */
export function auditPeople(
  members: { user_id: number; nickname: string }[],
  page: LoadedAudit,
  person: number | undefined,
  locale: string,
): FilterItem[] {
  const people: FilterItem[] = members
    .map((m) => ({ id: String(m.user_id), label: m.nickname }))
    .toSorted((a, b) => a.label.localeCompare(b.label, locale));
  if (person !== undefined && !people.some((p) => p.id === String(person))) {
    const items = page.ok ? page.data.items : [];
    const name =
      items.find((e) => e.actor?.user_id === person)?.actor?.name ??
      items.find((e) => e.target?.type === "user" && e.target.id === person)
        ?.target?.name;
    if (name) people.push({ id: String(person), label: name });
  }
  return people;
}
