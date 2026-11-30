import { createSignal, For, Show, type JSX } from "solid-js";
import { FiEdit2, FiPlus, FiTrash2 } from "solid-icons/fi";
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

interface FormErrors {
  name?: string;
  quantity?: string;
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
  const [productName, setProductName] = createSignal("");
  const [productQuantity, setProductQuantity] = createSignal("");
  const [feedback, setFeedback] = createSignal("");
  const [errors, setErrors] = createSignal<FormErrors>({});

  function addProduct(event: SubmitEvent): void {
    event.preventDefault();
    setFeedback("");

    const name = productName().trim();
    const quantityText = productQuantity().trim();
    const quantity = Number(quantityText);
    const nextErrors: FormErrors = {};

    if (name.length < 3 || name.length > 256) {
      nextErrors.name = "Название должно содержать от 3 до 256 символов.";
    }

    if (quantityText === "") {
      nextErrors.quantity = "Укажите количество продукта.";
    } else if (!Number.isFinite(quantity) || quantity < 0) {
      nextErrors.quantity = "Количество должно быть числом не меньше нуля.";
    }

    setErrors(nextErrors);

    if (nextErrors.name || nextErrors.quantity) {
      return;
    }

    const newProduct: Product = {
      id: crypto.randomUUID(),
      name,
      quantity,
      unit: "г",
      created_at: new Date().toISOString(),
      updated_at: null,
      deleted_at: null,
    };

    setProducts((currentProducts) => [...currentProducts, newProduct]);
    setProductName("");
    setProductQuantity("");
    setFeedback("Продукт добавлен.");
  }

  return (
    <section class={styles.page} aria-labelledby="products-title">
      <h1 id="products-title">Продукты</h1>
      <p class={styles.counter}>Всего продуктов: {products().length}</p>

      <form class={styles.form} aria-labelledby="create-product-title" onSubmit={addProduct} noValidate>
        <h2 id="create-product-title">Новый продукт</h2>

        <div class={styles.fields}>
          <div class={styles.field}>
            <label for="product-name">Название</label>
            <input
              id="product-name"
              name="name"
              type="text"
              required
              minLength={3}
              maxLength={256}
              value={productName()}
              aria-invalid={Boolean(errors().name)}
              aria-describedby={errors().name ? "product-name-error" : undefined}
              onInput={(event) => {
                setProductName(event.currentTarget.value);
                setFeedback("");
              }}
            />
            <Show when={errors().name}>
              <p id="product-name-error" class={styles.error} role="alert">
                {errors().name}
              </p>
            </Show>
          </div>

          <div class={styles.field}>
            <label for="product-quantity">Количество, г</label>
            <input
              id="product-quantity"
              name="quantity"
              type="number"
              required
              min="0"
              step="any"
              value={productQuantity()}
              aria-invalid={Boolean(errors().quantity)}
              aria-describedby={errors().quantity ? "product-quantity-error" : undefined}
              onInput={(event) => {
                setProductQuantity(event.currentTarget.value);
                setFeedback("");
              }}
            />
            <Show when={errors().quantity}>
              <p id="product-quantity-error" class={styles.error} role="alert">
                {errors().quantity}
              </p>
            </Show>
          </div>
        </div>

        <div class={styles.formActions}>
          <button type="submit" class={styles.primaryButton}>
            <FiPlus size={18} aria-hidden="true" />
            Добавить продукт
          </button>
        </div>

        <p class={styles.feedback} role="status">
          {feedback()}
        </p>
      </form>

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
                <th scope="col" class={styles.actionsHeading}>Действия</th>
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
                    <td>
                      <div class={styles.rowActions}>
                        <button
                          type="button"
                          class={styles.iconButton}
                          disabled
                          aria-label={`Изменить продукт: ${product.name}`}
                          title="Редактирование недоступно"
                        >
                          <FiEdit2 size={18} aria-hidden="true" />
                        </button>
                        <button
                          type="button"
                          class={styles.iconButton}
                          disabled
                          aria-label={`Удалить продукт: ${product.name}`}
                          title="Удаление недоступно"
                        >
                          <FiTrash2 size={18} aria-hidden="true" />
                        </button>
                      </div>
                    </td>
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