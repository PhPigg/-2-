import type { JSX } from "solid-js";
import styles from "./ProductsPage.module.css";

interface Product {
  id: string;
  name: string;
  quantity: number;
  unit: string;
  created_at: string;
  updated_at: string | null;
  deleted_at: string | null;
}

const initialProducts: Product[] = [
  {
    id: "mock-product-1",
    name: "Куриное филе",
    quantity: 1200,
    unit: "г",
    created_at: "2026-09-25T10:00:00.000Z",
    updated_at: null,
    deleted_at: null,
  },
  {
    id: "mock-product-2",
    name: "Рис жасмин",
    quantity: 800,
    unit: "г",
    created_at: "2026-09-25T10:15:00.000Z",
    updated_at: "2026-09-26T08:30:00.000Z",
    deleted_at: null,
  },
  {
    id: "mock-product-3",
    name: "Оливковое масло",
    quantity: 500,
    unit: "мл",
    created_at: "2026-09-25T10:30:00.000Z",
    updated_at: null,
    deleted_at: null,
  },
];

export function ProductsPage(): JSX.Element {
  return (
    <section class={styles.page} aria-labelledby="products-title">
      <h1 id="products-title">Продукты</h1>
      <p class={styles.counter}>Всего продуктов: {initialProducts.length}</p>
      <div class={styles.tableScroll}>
        <table class={styles.table} aria-label="Список продуктов">
          <thead>
            <tr>
              <th scope="col">Название</th>
              <th scope="col" class={styles.amount}>Количество</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>Куриное филе</td>
              <td class={styles.amount}>1 200 г</td>
            </tr>
            <tr>
              <td>Рис жасмин</td>
              <td class={styles.amount}>800 г</td>
            </tr>
            <tr>
              <td>Оливковое масло</td>
              <td class={styles.amount}>500 мл</td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  );
}