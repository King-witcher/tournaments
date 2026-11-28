import { createNavigation } from "next-intl/navigation";

import { routing } from "./routing";

// Use estes no lugar de next/link e next/navigation: põem o idioma (o atual, ou o pedido) sem levá-lo ao endereço.
export const { Link, redirect, usePathname, useRouter, getPathname } =
  createNavigation(routing);

/** Destino de link ou navegação: o caminho sem o idioma, ou `{ pathname, query }`. */
export type Href = Parameters<ReturnType<typeof useRouter>["push"]>[0];
