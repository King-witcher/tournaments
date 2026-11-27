import { getCurrentUser } from "@/features/auth/server";
import { FeedbackButton } from "./feedback-button";

/**
 * O feedback no cabeçalho, só com sessão. Um por conta (`key`): o rascunho
 * de uma não passa para outra. Lê a sessão (a mesma busca do menu da
 * pessoa): fica em `<Suspense>`.
 */
export async function FeedbackAction() {
  const user = await getCurrentUser();
  if (!user) return null;
  return <FeedbackButton key={user.id} />;
}
