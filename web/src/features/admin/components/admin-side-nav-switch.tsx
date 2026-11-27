"use client";

import type { ReactNode } from "react";

import { usePathname } from "@/i18n/navigation";

/**
 * O menu da administração só nos endereços dela: o Next guarda o layout de
 * uma área que se deixou, escondido, e o menu escondido recuaria o conteúdo
 * das outras páginas (como o da conta, `AccountSideNavSwitch`).
 */
export function AdminSideNavSwitch({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  if (pathname !== "/admin" && !pathname.startsWith("/admin/")) return null;
  return children;
}
