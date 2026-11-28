/** Um inteiro positivo do endereço (`?team_size=2`); qualquer outra coisa, nada. */
export function positiveParam(
  value: string | string[] | undefined,
): number | undefined {
  if (typeof value !== "string" || !/^[1-9][0-9]{0,8}$/.test(value)) {
    return undefined;
  }
  return Number(value);
}

/** O endereço `base` com os filtros, sem os vazios. */
export function statisticsHref(
  base: string,
  query: Record<string, number | undefined>,
) {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) {
    if (value !== undefined) params.set(key, String(value));
  }
  const search = params.toString();
  return search ? `${base}?${search}` : base;
}
