import { createSignal, For, Show, type JSX } from "solid-js";
import { AlertDialog } from "@kobalte/core/alert-dialog";
import { Content as DialogContent, Dialog } from "@kobalte/core/dialog";
import { FiEdit2, FiPlus, FiSave, FiTrash2, FiX } from "solid-icons/fi";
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

  const [editingId, setEditingId] = createSignal<string | null>(null);
  const [editName, setEditName] = createSignal("");
  const [editQuantity, setEditQuantity] = createSignal("");
  const [editErrors, setEditErrors] = createSignal<FormErrors>({});
  let editButtonId = "";

  const [selectedIds, setSelectedIds] = createSignal<string[]>([]);
  const [productsToDelete, setProductsToDelete] = createSignal<Product[]>([]);

  function toggleSelection(id: string, checked: boolean): void {
    setSelectedIds((currentIds) =>
      checked
        ? currentIds.includes(id)
          ? currentIds
          : [...currentIds, id]
        : currentIds.filter((selectedId) => selectedId !== id)
    );
  }

  function requestDeletion(): void {
    const selectedProducts = products().filter((product) =>
      selectedIds().includes(product.id)
    );
    if (selectedProducts.length === 0) {
      return;
    }

    setFeedback("");
    setProductsToDelete(selectedProducts);
  }

  function cancelDeletion(): void {
    setProductsToDelete([]);
  }

  function confirmDeletion(): void {
    const pendingProducts = productsToDelete();
    if (pendingProducts.length === 0) {
      return;
    }

    const idsToDelete = pendingProducts.map((product) => product.id);
    setProducts((currentProducts) =>
      currentProducts.filter((product) => !idsToDelete.includes(product.id))
    );
    setSelectedIds((currentIds) =>
      currentIds.filter((id) => !idsToDelete.includes(id))
    );
    setFeedback(`Удалено записей: ${pendingProducts.length}.`);
    setProductsToDelete([]);
  }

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

  function startEditing(product: Product): void {
    editButtonId = `edit-product-${product.id}`;
    setEditName(product.name);
    setEditQuantity(String(product.quantity));
    setEditErrors({});
    setFeedback("");
    setEditingId(product.id);
  }

  function closeEditor(): void {
    setEditingId(null);
    setEditName("");
    setEditQuantity("");
    setEditErrors({});
  }

  function saveProduct(event: SubmitEvent): void {
    event.preventDefault();

    const id = editingId();
    if (id === null) {
      return;
    }

    const name = editName().trim();
    const quantityText = editQuantity().trim();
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

    setEditErrors(nextErrors);

    if (nextErrors.name || nextErrors.quantity) {
      return;
    }

    setProducts((currentProducts) =>
      currentProducts.map((product) =>
        product.id === id
          ? { ...product, name, quantity, updated_at: new Date().toISOString() }
          : product
      )
    );
    setFeedback("Изменения сохранены.");
    closeEditor();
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

      <div class={styles.selectionToolbar}>
        <p class={styles.selectionCounter} aria-live="polite">
          Выбрано записей: {selectedIds().length}
        </p>
        <button
          id="delete-selected"
          type="button"
          class={styles.dangerButton}
          disabled={selectedIds().length === 0}
          onClick={requestDeletion}
        >
          <FiTrash2 size={18} aria-hidden="true" />
          Удалить выбранные
        </button>
      </div>

      <Show when={products().length > 0} fallback={<p>Продуктов пока нет.</p>}>
        <div class={styles.tableScroll}>
          <table class={styles.table} aria-label="Список продуктов">
            <thead>
              <tr>
                <th scope="col" class={styles.selectionColumn}>Выбор</th>
                <th scope="col">Название</th>
                <th scope="col" class={styles.amount}>Количество</th>
                <th scope="col">Создано</th>
                <th scope="col">Обновлено</th>
                <th scope="col">Удалено</th>
                <th scope="col" class={styles.actionsHeading}>Действия</th>
              </tr>
            </thead>
            <tbody>
              <For each={products()}>
                {(product) => (
                  <tr data-selected={selectedIds().includes(product.id)}>
                    <td class={styles.selectionColumn}>
                      <label class={styles.selectionControl}>
                        <input
                          type="checkbox"
                          checked={selectedIds().includes(product.id)}
                          onChange={(event) =>
                            toggleSelection(product.id, event.currentTarget.checked)
                          }
                          aria-label={`Выбрать продукт: ${product.name}`}
                        />
                      </label>
                    </td>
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
                          id={`edit-product-${product.id}`}
                          type="button"
                          class={styles.iconButton}
                          onClick={() => startEditing(product)}
                          aria-label={`Изменить продукт: ${product.name}`}
                          title="Редактировать продукт"
                        >
                          <FiEdit2 size={18} aria-hidden="true" />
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

      <Dialog
        open={editingId() !== null}
        onOpenChange={(open) => {
          if (!open) {
            closeEditor();
          }
        }}
      >
        <Dialog.Portal>
          <Dialog.Overlay class={styles.dialogOverlay} />
          <div class={styles.dialogPositioner}>
            <DialogContent
              class={styles.dialogContent}
              onOpenAutoFocus={(event) => {
                event.preventDefault();
                document.getElementById("edit-product-name")?.focus();
              }}
              onCloseAutoFocus={(event) => {
                event.preventDefault();
                document.getElementById(editButtonId)?.focus();
              }}
              onPointerDownOutside={(event) => event.preventDefault()}
            >
              <div class={styles.dialogHeader}>
                <Dialog.Title class={styles.dialogTitle}>
                  Редактирование продукта
                </Dialog.Title>
                <Dialog.CloseButton
                  class={styles.dialogClose}
                  aria-label="Закрыть окно редактирования"
                  title="Закрыть"
                >
                  <FiX size={20} aria-hidden="true" />
                </Dialog.CloseButton>
              </div>

              <form onSubmit={saveProduct} noValidate>
                <div class={styles.editFields}>
                  <div class={styles.field}>
                    <label for="edit-product-name">Название</label>
                    <input
                      id="edit-product-name"
                      name="name"
                      type="text"
                      required
                      minLength={3}
                      maxLength={256}
                      value={editName()}
                      aria-invalid={Boolean(editErrors().name)}
                      aria-describedby={editErrors().name ? "edit-name-error" : undefined}
                      onInput={(event) => setEditName(event.currentTarget.value)}
                    />
                    <Show when={editErrors().name}>
                      <p id="edit-name-error" class={styles.error} role="alert">
                        {editErrors().name}
                      </p>
                    </Show>
                  </div>

                  <div class={styles.field}>
                    <label for="edit-product-quantity">Количество, г</label>
                    <input
                      id="edit-product-quantity"
                      name="quantity"
                      type="number"
                      required
                      min="0"
                      step="any"
                      value={editQuantity()}
                      aria-invalid={Boolean(editErrors().quantity)}
                      aria-describedby={editErrors().quantity ? "edit-quantity-error" : undefined}
                      onInput={(event) => setEditQuantity(event.currentTarget.value)}
                    />
                    <Show when={editErrors().quantity}>
                      <p id="edit-quantity-error" class={styles.error} role="alert">
                        {editErrors().quantity}
                      </p>
                    </Show>
                  </div>
                </div>

                <div class={styles.dialogActions}>
                  <Dialog.CloseButton
                    class={styles.secondaryButton}
                    aria-label="Отмена"
                  >
                    Отмена
                  </Dialog.CloseButton>
                  <button type="submit" class={styles.primaryButton}>
                    <FiSave size={18} aria-hidden="true" />
                    Сохранить изменения
                  </button>
                </div>
              </form>
            </DialogContent>
          </div>
        </Dialog.Portal>
      </Dialog>

      <AlertDialog
        open={productsToDelete().length > 0}
        onOpenChange={(open) => {
          if (!open) {
            cancelDeletion();
          }
        }}
      >
        <AlertDialog.Portal>
          <AlertDialog.Overlay class={styles.confirmationOverlay} />
          <div class={styles.confirmationPositioner}>
            <AlertDialog.Content
              class={styles.confirmationContent}
              onOpenAutoFocus={(event) => {
                event.preventDefault();
                document.getElementById("cancel-deletion")?.focus();
              }}
              onCloseAutoFocus={(event) => {
                event.preventDefault();
                const target =
                  selectedIds().length > 0
                    ? document.getElementById("delete-selected")
                    : document.getElementById("product-name");
                target?.focus();
              }}
              onPointerDownOutside={(event) => event.preventDefault()}
            >
              <AlertDialog.Title class={styles.confirmationTitle}>
                Подтверждение удаления
              </AlertDialog.Title>
              <AlertDialog.Description class={styles.confirmationDescription}>
                Удалить выбранные записи ({productsToDelete().length}) из списка? Это действие нельзя отменить.
              </AlertDialog.Description>
              <ul class={styles.confirmationList}>
                <For each={productsToDelete()}>
                  {(product) => <li>{product.name}</li>}
                </For>
              </ul>
              <div class={styles.confirmationActions}>
                <AlertDialog.CloseButton
                  id="cancel-deletion"
                  class={styles.secondaryButton}
                  aria-label="Отменить"
                >
                  Отменить
                </AlertDialog.CloseButton>
                <button
                  type="button"
                  class={styles.dangerButton}
                  onClick={confirmDeletion}
                >
                  <FiTrash2 size={18} aria-hidden="true" />
                  Подтвердить
                </button>
              </div>
            </AlertDialog.Content>
          </div>
        </AlertDialog.Portal>
      </AlertDialog>
    </section>
  );
}