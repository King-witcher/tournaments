"use client";

import { useEffect, useRef, useState } from "react";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import { FormRow } from "@/shared/ui/form-row";
import { Search } from "@/shared/ui/search";
import { listHref } from "../lib/admin-query";

/** Espera entre a última tecla e a busca. */
const DEBOUNCE_MS = 400;

type Props = {
  /** A lista (`/admin/tenants`). */
  base: string;
  /** A busca do endereço. */
  query?: string;
  label: string;
};

/**
 * A busca de uma lista que a API pagina: a cada pausa na digitação (e no
 * Enter), o endereço muda, com a página 1; a tabela fica em esqueleto até
 * chegar. Limpar volta à lista inteira.
 */
export function AdminSearch({ base, query, label }: Props) {
  const { navigate } = useSearchTransition();
  const [value, setValue] = useState(query ?? "");
  const wanted = value.trim();
  // O último pedido: a recarga do pending não repete a busca.
  const asked = useRef(query ?? "");
  const go = useRef<(q: string) => void>(() => {});
  go.current = (q: string) => {
    if (q === asked.current) return;
    asked.current = q;
    navigate(listHref(base, { q: q || undefined }));
  };

  useEffect(() => {
    const timer = setTimeout(() => go.current(wanted), DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [wanted]);

  return (
    <FormRow columns={2}>
      <Search
        labelText={label}
        placeholder={label}
        size="lg"
        value={value}
        onChange={(event) => setValue(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") go.current(wanted);
        }}
      />
    </FormRow>
  );
}
