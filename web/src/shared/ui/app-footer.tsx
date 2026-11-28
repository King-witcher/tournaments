import type { ReactNode } from "react";

import styles from "./app-footer.module.scss";
import { Column, Grid } from "./carbon/grid";
import { LocaleSwitcher } from "./locale-switcher";

type Props = {
  /** Os links do site (`Link` `size="sm"`), depois do idioma: os termos e a privacidade. */
  children?: ReactNode;
};

/**
 * O rodapé de todas as páginas, depois do `AppContent`, no fim da tela mesmo
 * em página curta (`globals.scss`): o idioma e os links do site, lado a lado
 * (no celular, os links embaixo).
 */
export function AppFooter({ children }: Props) {
  return (
    <footer className={styles.footer}>
      <Grid className={styles.grid}>
        <Column sm={4} md={8} lg={16}>
          <div className={styles.row}>
            <LocaleSwitcher />
            {children && <div className={styles.links}>{children}</div>}
          </div>
        </Column>
      </Grid>
    </footer>
  );
}
