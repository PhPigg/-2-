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
        Это хедер.
      </header>
      <aside class={`${styles.aside} ${navbarStyles.navigationBar}`}>
        <div>
          <h2 class={navbarStyles.navigationMenuLabel}>Меню</h2>
        </div>
        <button class={navbarStyles.navigationButton}>
          <FiCoffee size={20} />
          <A href="/dishes">Блюда</A>
        </button>
        <button class={navbarStyles.navigationButton}>
          <FiShoppingBag size={20} />
          <A href="/products">Продукты</A>
        </button>
        <button class={navbarStyles.navigationButton}>
          <FiBookOpen size={20} />
          <A href="/recipes">Рецепты</A>
        </button>
        <button class={navbarStyles.navigationButton}>
          <FiClock size={20} />
          <A href="/cookings">Готовка</A>
        </button>
      </aside>
      <main class={styles.main}>
        {props.children}
      </main>
      <footer class={styles.footer}>
        Это футер.
      </footer>
    </section>
  );
}