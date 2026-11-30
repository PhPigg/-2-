import { createSignal, For, Show, type JSX } from "solid-js";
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

const dateFormatter = new Intl.DateTimeFormat("ru-RU", {
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
  hour: "2-digit",
  minute: "2-digit",
  timeZone: "UTC",
});

function formatDate(value: string | null | undefined): string {
  if (value === null || value === undefined) {
    return "Не указано";
  }

  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return "Некорректная дата";
  }

  return dateFormatter.format(date);
}

export function ProductsPage(): JSX.Element {
  const [products, setProducts] = createSignal<Product[]>(initialProducts);

  return (
    <section class={styles.page} aria-labelledby="products-title">
      <h1 id="products-title">Продукты</h1>
      <p class={styles.counter}>Всего продуктов: {products().length}</p>

      <Show when={products().length > 0} fallback={<p>Продуктов пока нет.</p>}>
        <div class={styles.tableScroll}>
          <table class={styles.table} aria-label="Список продуктов">
            <thead>
              <tr>
                <th scope="col">Название</th>
                <th scope="col" class={styles.amount}>Количество</th>
                <th scope="col">Создано (UTC)</th>
                <th scope="col">Обновлено (UTC)</th>
                <th scope="col">Удалено (UTC)</th>
              </tr>
            </thead>
            <tbody>
              <For each={products()}>
                {(product) => (
                  <tr>
                    <td>{product.name}</td>
                    <td class={styles.amount}>
                      {product.quantity} {product.unit}
                    </td>
                    <td>{formatDate(product.created_at)}</td>
                    <td>{formatDate(product.updated_at)}</td>
                    <td>{formatDate(product.deleted_at)}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </div>
      </Show>
    </section>
  );
}