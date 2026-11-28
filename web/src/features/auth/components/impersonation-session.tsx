import { getCurrentUser } from "../server";
import { ImpersonationNotice } from "./impersonation-notice";

/**
 * O aviso da personificação no topo do conteúdo, só quando há uma (a mesma
 * sessão que o cabeçalho já leu). Fica em `<Suspense>`, sem esqueleto: para
 * quase todo mundo não desenha nada.
 */
export async function ImpersonationSession() {
  const user = await getCurrentUser();
  if (!user?.impersonation) return null;
  return (
    <ImpersonationNotice
      name={user.display_name}
      write={user.impersonation.write}
      expiresAt={user.impersonation.expires_at}
    />
  );
}
