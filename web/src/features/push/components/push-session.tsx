import { getCurrentUser } from "@/features/auth/server";
import { PushLocaleSync } from "./push-locale-sync";

/**
 * Para quem está logado: a inscrição de Web Push deste navegador acompanha o
 * idioma e a conta. Não com a sessão de um superadmin vendo como outra conta:
 * os avisos dela viriam para o navegador dele (a API também recusa). Lê a
 * sessão: fica em `<Suspense>`, sem esqueleto (não desenha nada).
 */
export async function PushSession() {
  const user = await getCurrentUser();
  return user && !user.impersonation ? (
    <PushLocaleSync userId={user.id} />
  ) : null;
}
