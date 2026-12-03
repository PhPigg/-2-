import { createSignal, For, Show, type JSX } from "solid-js";
import { AlertDialog } from "@kobalte/core/alert-dialog";
import { Content as DialogContent, Dialog } from "@kobalte/core/dialog";
import { FiEdit2, FiPlus, FiSave, FiTrash2, FiX } from "solid-icons/fi";
import styles from "./ProductsPage.module.css";

export interface Cooking {
  id: string;
  dish_name: string;
  portions: number;
  cooked_at: string;
  created_at: string;
  deleted_at: string | null;
}

interface FormErrors {
  dish_name?: string;
  portions?: string;
}

const initialCookings: Cooking[] = [
  {
    id: "mock-cooking-1",
    dish_name: "Курица с рисом",
    portions: 2,
    cooked_at: "2026-09-26T12:00:00.000Z",
    created_at: "2026-09-26T12:00:00.000Z",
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
  if (!value) {
    return "Не указано";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return "Некорректная дата";
  }
  return dateFormatter.format(date);
}

export function CookingsPage(): JSX.Element {
  const [cookings, setCookings] = createSignal<Cooking[]>(initialCookings);
  const [dishNameInput, setDishNameInput] = createSignal("");
  const [portionsInput, setPortionsInput] = createSignal("");
  const [feedback, setFeedback] = createSignal("");
  const [errors, setErrors] = createSignal<FormErrors>({});

  const [editingId, setEditingId] = createSignal<string | null>(null);
  const [editDishName, setEditDishName] = createSignal("");
  const [editPortions, setEditPortions] = createSignal("");
  const [editErrors, setEditErrors] = createSignal<FormErrors>({});
  let editButtonId = "";

  const [selectedIds, setSelectedIds] = createSignal<string[]>([]);
  const [cookingsToDelete, setCookingsToDelete] = createSignal<Cooking[]>([]);

  function validate(
    rawDish: string,
    rawPortions: string
  ): {
    errors: FormErrors;
    values?: { dish_name: string; portions: number };
  } {
    const nextErrors: FormErrors = {};
    const dish_name = rawDish.trim();
    const portions = Number(rawPortions.trim());

    if (dish_name.length < 3 || dish_name.length > 256) {
      nextErrors.dish_name = "Название блюда должно быть от 3 до 256 символов.";
    }
    if (
      rawPortions.trim() === "" ||
      !Number.isInteger(portions) ||
      portions <= 0
    ) {
      nextErrors.portions = "Количество порций должно быть целым числом больше 0.";
    }

    if (Object.keys(nextErrors).length > 0) {
      return { errors: nextErrors };
    }

    return {
      errors: {},
      values: { dish_name, portions },
    };
  }

  function toggleSelection(id: string, checked: boolean): void {
    setSelectedIds((current) =>
      checked
        ? current.includes(id)
          ? current
          : [...current, id]
        : current.filter((itemId) => itemId !== id)
    );
  }

  function requestDeletion(): void {
    const selected = cookings().filter((c) => selectedIds().includes(c.id));
    if (selected.length === 0) return;
    setFeedback("");
    setCookingsToDelete(selected);
  }

  function cancelDeletion(): void {
    setCookingsToDelete([]);
  }

  function confirmDeletion(): void {
    const pending = cookingsToDelete();
    if (pending.length === 0) return;
    const ids = pending.map((c) => c.id);

    setCookings((curr) => curr.filter((c) => !ids.includes(c.id)));
    setSelectedIds((curr) => curr.filter((id) => !ids.includes(id)));
    setFeedback(`Удалено записей: ${pending.length}.`);
    setCookingsToDelete([]);
  }

  function addCooking(event: SubmitEvent): void {
    event.preventDefault();
    setFeedback("");

    const check = validate(dishNameInput(), portionsInput());
    setErrors(check.errors);
    if (!check.values) return;

    const now = new Date().toISOString();
    const newCooking: Cooking = {
      id: crypto.randomUUID(),
      ...check.values,
      cooked_at: now,
      created_at: now,
      deleted_at: null,
    };

    setCookings((curr) => [...curr, newCooking]);
    setDishNameInput("");
    setPortionsInput("");
    setFeedback("Готовка добавлена.");
  }

  function startEditing(cooking: Cooking): void {
    editButtonId = `edit-cooking-${cooking.id}`;
    setEditDishName(cooking.dish_name);
    setEditPortions(String(cooking.portions));
    setEditErrors({});
    setFeedback("");
    setEditingId(cooking.id);
  }

  function closeEditor(): void {
    setEditingId(null);
    setEditErrors({});
  }

  function saveCooking(event: SubmitEvent): void {
    event.preventDefault();
    const id = editingId();
    if (!id) return;

    const check = validate(editDishName(), editPortions());
    setEditErrors(check.errors);
    if (!check.values) return;

    setCookings((curr) =>
      curr.map((c) =>
        c.id === id ? { ...c, ...check.values! } : c
      )
    );
    setFeedback("Изменения сохранены.");
    closeEditor();
  }

  return (
    <section class={styles.page} aria-labelledby="cookings-title">
      <h1 id="cookings-title">Готовка</h1>
      <p class={styles.counter}>Всего записей: {cookings().length}</p>

      <form class={styles.form} onSubmit={addCooking} noValidate>
        <h2>Новая готовка</h2>

        <div class={styles.fields}>
          <div class={styles.field}>
            <label for="cooking-dish">Блюдо</label>
            <input
              id="cooking-dish"
              type="text"
              value={dishNameInput()}
              aria-invalid={Boolean(errors().dish_name)}
              onInput={(e) => {
                setDishNameInput(e.currentTarget.value);
                setFeedback("");
              }}
            />
            <Show when={errors().dish_name}>
              <p class={styles.error} role="alert">{errors().dish_name}</p>
            </Show>
          </div>

          <div class={styles.field}>
            <label for="cooking-portions">Количество порций</label>
            <input
              id="cooking-portions"
              type="number"
              min="1"
              step="1"
              value={portionsInput()}
              aria-invalid={Boolean(errors().portions)}
              onInput={(e) => setPortionsInput(e.currentTarget.value)}
            />
            <Show when={errors().portions}>
              <p class={styles.error} role="alert">{errors().portions}</p>
            </Show>
          </div>
        </div>

        <div class={styles.formActions}>
          <button type="submit" class={styles.primaryButton}>
            <FiPlus size={18} aria-hidden="true" />
            Добавить готовку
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
          id="delete-selected-cookings"
          type="button"
          class={styles.dangerButton}
          disabled={selectedIds().length === 0}
          onClick={requestDeletion}
        >
          <FiTrash2 size={18} aria-hidden="true" />
          Удалить выбранные
        </button>
      </div>

      <Show when={cookings().length > 0} fallback={<p>Записей о готовке пока нет.</p>}>
        <div class={styles.tableScroll}>
          <table class={styles.table} aria-label="История готовки">
            <thead>
              <tr>
                <th scope="col" class={styles.selectionColumn}>Выбор</th>
                <th scope="col">Блюдо</th>
                <th scope="col" class={styles.amount}>Порций</th>
                <th scope="col">Приготовлено</th>
                <th scope="col">Создано</th>
                <th scope="col" class={styles.actionsHeading}>Действия</th>
              </tr>
            </thead>
            <tbody>
              <For each={cookings()}>
                {(cooking) => (
                  <tr data-selected={selectedIds().includes(cooking.id)}>
                    <td class={styles.selectionColumn}>
                      <label class={styles.selectionControl}>
                        <input
                          type="checkbox"
                          checked={selectedIds().includes(cooking.id)}
                          onChange={(e) =>
                            toggleSelection(cooking.id, e.currentTarget.checked)
                          }
                          aria-label={`Выбрать запись: ${cooking.dish_name}`}
                        />
                      </label>
                    </td>
                    <td>{cooking.dish_name}</td>
                    <td class={styles.amount}>{cooking.portions}</td>
                    <td>{formatDate(cooking.cooked_at)}</td>
                    <td>{formatDate(cooking.created_at)}</td>
                    <td>
                      <div class={styles.rowActions}>
                        <button
                          id={`edit-cooking-${cooking.id}`}
                          type="button"
                          class={styles.iconButton}
                          onClick={() => startEditing(cooking)}
                          aria-label={`Изменить готовку: ${cooking.dish_name}`}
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
        onOpenChange={(open) => !open && closeEditor()}
      >
        <Dialog.Portal>
          <Dialog.Overlay class={styles.dialogOverlay} />
          <div class={styles.dialogPositioner}>
            <DialogContent
              class={styles.dialogContent}
              onCloseAutoFocus={(e) => {
                e.preventDefault();
                document.getElementById(editButtonId)?.focus();
              }}
              onPointerDownOutside={(e) => e.preventDefault()}
            >
              <div class={styles.dialogHeader}>
                <Dialog.Title class={styles.dialogTitle}>
                  Редактирование готовки
                </Dialog.Title>
                <Dialog.CloseButton class={styles.dialogClose} aria-label="Закрыть">
                  <FiX size={20} aria-hidden="true" />
                </Dialog.CloseButton>
              </div>

              <form onSubmit={saveCooking} noValidate>
                <div class={styles.editFields}>
                  <div class={styles.field}>
                    <label for="edit-cooking-dish">Блюдо</label>
                    <input
                      id="edit-cooking-dish"
                      type="text"
                      value={editDishName()}
                      aria-invalid={Boolean(editErrors().dish_name)}
                      onInput={(e) => setEditDishName(e.currentTarget.value)}
                    />
                    <Show when={editErrors().dish_name}>
                      <p class={styles.error} role="alert">{editErrors().dish_name}</p>
                    </Show>
                  </div>

                  <div class={styles.field}>
                    <label for="edit-cooking-portions">Количество порций</label>
                    <input
                      id="edit-cooking-portions"
                      type="number"
                      min="1"
                      step="1"
                      value={editPortions()}
                      aria-invalid={Boolean(editErrors().portions)}
                      onInput={(e) => setEditPortions(e.currentTarget.value)}
                    />
                    <Show when={editErrors().portions}>
                      <p class={styles.error} role="alert">{editErrors().portions}</p>
                    </Show>
                  </div>
                </div>

                <div class={styles.dialogActions}>
                  <Dialog.CloseButton class={styles.secondaryButton}>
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
        open={cookingsToDelete().length > 0}
        onOpenChange={(open) => !open && cancelDeletion()}
      >
        <AlertDialog.Portal>
          <AlertDialog.Overlay class={styles.confirmationOverlay} />
          <div class={styles.confirmationPositioner}>
            <AlertDialog.Content
              class={styles.confirmationContent}
              onPointerDownOutside={(e) => e.preventDefault()}
            >
              <AlertDialog.Title class={styles.confirmationTitle}>
                Подтверждение удаления
              </AlertDialog.Title>
              <AlertDialog.Description class={styles.confirmationDescription}>
                Удалить выбранные записи ({cookingsToDelete().length})?
              </AlertDialog.Description>
              <ul class={styles.confirmationList}>
                <For each={cookingsToDelete()}>
                  {(c) => <li>{c.dish_name}</li>}
                </For>
              </ul>
              <div class={styles.confirmationActions}>
                <AlertDialog.CloseButton id="cancel-cooking-deletion" class={styles.secondaryButton}>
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