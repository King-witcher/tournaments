import { notFound } from "next/navigation";
import type { ReactNode } from "react";

import { SessionUnavailable } from "@/features/auth/components/session-unavailable";
import { getSession } from "@/features/auth/server";

/**
 * A área de administração só para o superadmin. Para quem não é (ou não
 * entrou), a mesma página "não encontrada" de um endereço que não existe: a
 * área não se revela. Com a API fora, a falha. Fica em `<Suspense>`.
 */
export async function AdminGate({ children }: { children: ReactNode }) {
  const session = await getSession();
  if (session.kind === "unavailable") return <SessionUnavailable />;
  if (session.kind !== "signed-in" || !session.user.is_superadmin) notFound();
  return children;
}
