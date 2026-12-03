import type { JSX } from "solid-js";
import type { RouteSectionProps } from "@solidjs/router";
import { A } from "@solidjs/router";
import { FiCoffee, FiShoppingBag, FiBookOpen, FiClock } from "solid-icons/fi";
import styles from "./Root.module.css";
import navbarStyles from "./NavigationBar.module.css";

export default function Root(props: RouteSectionProps): JSX.Element {
  return (
    <section class={styles.appContainer}>
      <header class={styles.header}>
        Общепит
      </header>
      <aside class={`${styles.aside} ${navbarStyles.navigationBar}`}>
        <div>
          <h2 class={navbarStyles.navigationMenuLabel}>Меню</h2>
        </div>
        <A href="/dishes" class={navbarStyles.navigationButton}>
          <FiCoffee size={20} />
          <span>Блюда</span>
        </A>
        <A href="/products" class={navbarStyles.navigationButton}>
          <FiShoppingBag size={20} />
          <span>Продукты</span>
        </A>
        <A href="/recipes" class={navbarStyles.navigationButton}>
          <FiBookOpen size={20} />
          <span>Рецепты</span>
        </A>
        <A href="/cookings" class={navbarStyles.navigationButton}>
          <FiClock size={20} />
          <span>Готовка</span>
        </A>
      </aside>
      <main class={styles.main}>
        {props.children}
      </main>
      <footer class={styles.footer}>
        © 2026 Система управления общепитом
      </footer>
    </section>
  );
}