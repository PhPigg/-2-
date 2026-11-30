import type { JSX } from "solid-js";
import styles from "./Root.module.css";

export default function Root(): JSX.Element {
  return (
    <section class={styles.appContainer}>
      <header class={styles.header}>
        Это хедер.
      </header>
      <aside class={styles.aside}>
        Это сайдбар.
      </aside>
      <main class={styles.main}>
        Это основное содержимое.
      </main>
      <footer class={styles.footer}>
        Это футер.
      </footer>
    </section>
  );
}