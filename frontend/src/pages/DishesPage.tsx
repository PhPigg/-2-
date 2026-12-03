import { createSignal, For, Show, type JSX } from "solid-js";
import { AlertDialog } from "@kobalte/core/alert-dialog";
import { Content as DialogContent, Dialog } from "@kobalte/core/dialog";
import { FiEdit2, FiPlus, FiSave, FiTrash2, FiX } from "solid-icons/fi";
import styles from "./ProductsPage.module.css";

export interface Dish {
  id: string;
  name: string;
  kind: string;
  output_grams: number;
  image: string | null;
  created_at: string;
  updated_at: string | null;
  deleted_at: string | null;
}

interface FormErrors {
  name?: string;
  kind?: string;
  output_grams?: string;
}

const initialDishes: Dish[] = [
  {
    id: "mock-dish-1",
    name: "Курица с рисом",
    kind: "Горячее",
    output_grams: 350,
    image: null,
    created_at: "2026-09-25T10:00:00.000Z",
    updated_at: null,
    deleted_at: null,
  },
  {
    id: "mock-dish-2",
    name: "Овощной салат",
    kind: "Салат",
    output_grams: 220,
    image: null,
    created_at: "2026-09-25T10:20:00.000Z",
    updated_at: "2026-09-26T09:10:00.000Z",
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

export function DishesPage(): JSX.Element {
  const [dishes, setDishes] = createSignal<Dish[]>(initialDishes);
  const [nameInput, setNameInput] = createSignal("");
  const [kindInput, setKindInput] = createSignal("");
  const [outputInput, setOutputInput] = createSignal("");
  const [imageInput, setImageInput] = createSignal("");
  const [feedback, setFeedback] = createSignal("");
  const [errors, setErrors] = createSignal<FormErrors>({});

  const [editingId, setEditingId] = createSignal<string | null>(null);
  const [editName, setEditName] = createSignal("");
  const [editKind, setEditKind] = createSignal("");
  const [editOutput, setEditOutput] = createSignal("");
  const [editImage, setEditImage] = createSignal("");
  const [editErrors, setEditErrors] = createSignal<FormErrors>({});
  let editButtonId = "";

  const [selectedIds, setSelectedIds] = createSignal<string[]>([]);
  const [dishesToDelete, setDishesToDelete] = createSignal<Dish[]>([]);

  function validate(
    rawName: string,
    rawKind: string,
    rawOutput: string
  ): {
    errors: FormErrors;
    values?: { name: string; kind: string; output_grams: number };
  } {
    const nextErrors: FormErrors = {};
    const name = rawName.trim();
    const kind = rawKind.trim();
    const output = Number(rawOutput.trim());

    if (name.length < 3 || name.length > 256) {
      nextErrors.name = "Название должно содержать от 3 до 256 символов.";
    }
    if (kind.length < 2 || kind.length > 128) {
      nextErrors.kind = "Укажите тип блюда (от 2 символов).";
    }
    if (rawOutput.trim() === "" || !Number.isFinite(output) || output < 0) {
      nextErrors.output_grams = "Выход должен быть числом не меньше нуля.";
    }

    if (Object.keys(nextErrors).length > 0) {
      return { errors: nextErrors };
    }

    return {
      errors: {},
      values: { name, kind, output_grams: output },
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
    const selected = dishes().filter((d) => selectedIds().includes(d.id));
    if (selected.length === 0) return;
    setFeedback("");
    setDishesToDelete(selected);
  }

  function cancelDeletion(): void {
    setDishesToDelete([]);
  }

  function confirmDeletion(): void {
    const pending = dishesToDelete();
    if (pending.length === 0) return;
    const ids = pending.map((d) => d.id);

    setDishes((curr) => curr.filter((d) => !ids.includes(d.id)));
    setSelectedIds((curr) => curr.filter((id) => !ids.includes(id)));
    setFeedback(`Удалено записей: ${pending.length}.`);
    setDishesToDelete([]);
  }

  function addDish(event: SubmitEvent): void {
    event.preventDefault();
    setFeedback("");

    const check = validate(nameInput(), kindInput(), outputInput());
    setErrors(check.errors);
    if (!check.values) return;

    const imageTrimmed = imageInput().trim();
    const newDish: Dish = {
      id: crypto.randomUUID(),
      name: check.values.name,
      kind: check.values.kind,
      output_grams: check.values.output_grams,
      image: imageTrimmed.length > 0 ? imageTrimmed : null,
      created_at: new Date().toISOString(),
      updated_at: null,
      deleted_at: null,
    };

    setDishes((curr) => [...curr, newDish]);
    setNameInput("");
    setKindInput("");
    setOutputInput("");
    setImageInput("");
    setFeedback("Блюдо добавлено.");
  }

  function startEditing(dish: Dish): void {
    editButtonId = `edit-dish-${dish.id}`;
    setEditName(dish.name);
    setEditKind(dish.kind);
    setEditOutput(String(dish.output_grams));
    setEditImage(dish.image ?? "");
    setEditErrors({});
    setFeedback("");
    setEditingId(dish.id);
  }

  function closeEditor(): void {
    setEditingId(null);
    setEditErrors({});
  }

  function saveDish(event: SubmitEvent): void {
    event.preventDefault();
    const id = editingId();
    if (!id) return;

    const check = validate(editName(), editKind(), editOutput());
    setEditErrors(check.errors);
    if (!check.values) return;

    const imageTrimmed = editImage().trim();
    setDishes((curr) =>
      curr.map((d) =>
        d.id === id
          ? {
              ...d,
              name: check.values!.name,
              kind: check.values!.kind,
              output_grams: check.values!.output_grams,
              image: imageTrimmed.length > 0 ? imageTrimmed : null,
              updated_at: new Date().toISOString(),
            }
          : d
      )
    );
    setFeedback("Изменения сохранены.");
    closeEditor();
  }

  return (
    <section class={styles.page} aria-labelledby="dishes-title">
      <h1 id="dishes-title">Блюда</h1>
      <p class={styles.counter}>Всего блюд: {dishes().length}</p>

      <form class={styles.form} onSubmit={addDish} noValidate>
        <h2>Новое блюдо</h2>

        <div class={styles.fields}>
          <div class={styles.field}>
            <label for="dish-name">Название</label>
            <input
              id="dish-name"
              type="text"
              value={nameInput()}
              aria-invalid={Boolean(errors().name)}
              onInput={(e) => {
                setNameInput(e.currentTarget.value);
                setFeedback("");
              }}
            />
            <Show when={errors().name}>
              <p class={styles.error} role="alert">{errors().name}</p>
            </Show>
          </div>

          <div class={styles.field}>
            <label for="dish-kind">Тип блюда</label>
            <input
              id="dish-kind"
              type="text"
              value={kindInput()}
              aria-invalid={Boolean(errors().kind)}
              onInput={(e) => setKindInput(e.currentTarget.value)}
            />
            <Show when={errors().kind}>
              <p class={styles.error} role="alert">{errors().kind}</p>
            </Show>
          </div>

          <div class={styles.field}>
            <label for="dish-output">Выход, г</label>
            <input
              id="dish-output"
              type="number"
              min="0"
              step="any"
              value={outputInput()}
              aria-invalid={Boolean(errors().output_grams)}
              onInput={(e) => setOutputInput(e.currentTarget.value)}
            />
            <Show when={errors().output_grams}>
              <p class={styles.error} role="alert">{errors().output_grams}</p>
            </Show>
          </div>

          <div class={styles.field}>
            <label for="dish-image">Изображение (необязательно)</label>
            <input
              id="dish-image"
              type="text"
              value={imageInput()}
              onInput={(e) => setImageInput(e.currentTarget.value)}
            />
          </div>
        </div>

        <div class={styles.formActions}>
          <button type="submit" class={styles.primaryButton}>
            <FiPlus size={18} aria-hidden="true" />
            Добавить блюдо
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
          id="delete-selected-dishes"
          type="button"
          class={styles.dangerButton}
          disabled={selectedIds().length === 0}
          onClick={requestDeletion}
        >
          <FiTrash2 size={18} aria-hidden="true" />
          Удалить выбранные
        </button>
      </div>

      <Show when={dishes().length > 0} fallback={<p>Блюд пока нет.</p>}>
        <div class={styles.tableScroll}>
          <table class={styles.table} aria-label="Список блюд">
            <thead>
              <tr>
                <th scope="col" class={styles.selectionColumn}>Выбор</th>
                <th scope="col">Название</th>
                <th scope="col">Тип</th>
                <th scope="col" class={styles.amount}>Выход</th>
                <th scope="col">Создано</th>
                <th scope="col">Обновлено</th>
                <th scope="col" class={styles.actionsHeading}>Действия</th>
              </tr>
            </thead>
            <tbody>
              <For each={dishes()}>
                {(dish) => (
                  <tr data-selected={selectedIds().includes(dish.id)}>
                    <td class={styles.selectionColumn}>
                      <label class={styles.selectionControl}>
                        <input
                          type="checkbox"
                          checked={selectedIds().includes(dish.id)}
                          onChange={(e) =>
                            toggleSelection(dish.id, e.currentTarget.checked)
                          }
                          aria-label={`Выбрать блюдо: ${dish.name}`}
                        />
                      </label>
                    </td>
                    <td>{dish.name}</td>
                    <td>{dish.kind}</td>
                    <td class={styles.amount}>{dish.output_grams} г</td>
                    <td>{formatDate(dish.created_at)}</td>
                    <td>{formatDate(dish.updated_at)}</td>
                    <td>
                      <div class={styles.rowActions}>
                        <button
                          id={`edit-dish-${dish.id}`}
                          type="button"
                          class={styles.iconButton}
                          onClick={() => startEditing(dish)}
                          aria-label={`Изменить блюдо: ${dish.name}`}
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
                  Редактирование блюда
                </Dialog.Title>
                <Dialog.CloseButton class={styles.dialogClose} aria-label="Закрыть">
                  <FiX size={20} aria-hidden="true" />
                </Dialog.CloseButton>
              </div>

              <form onSubmit={saveDish} noValidate>
                <div class={styles.editFields}>
                  <div class={styles.field}>
                    <label for="edit-dish-name">Название</label>
                    <input
                      id="edit-dish-name"
                      type="text"
                      value={editName()}
                      aria-invalid={Boolean(editErrors().name)}
                      onInput={(e) => setEditName(e.currentTarget.value)}
                    />
                    <Show when={editErrors().name}>
                      <p class={styles.error} role="alert">{editErrors().name}</p>
                    </Show>
                  </div>

                  <div class={styles.field}>
                    <label for="edit-dish-kind">Тип блюда</label>
                    <input
                      id="edit-dish-kind"
                      type="text"
                      value={editKind()}
                      aria-invalid={Boolean(editErrors().kind)}
                      onInput={(e) => setEditKind(e.currentTarget.value)}
                    />
                    <Show when={editErrors().kind}>
                      <p class={styles.error} role="alert">{editErrors().kind}</p>
                    </Show>
                  </div>

                  <div class={styles.field}>
                    <label for="edit-dish-output">Выход, г</label>
                    <input
                      id="edit-dish-output"
                      type="number"
                      min="0"
                      step="any"
                      value={editOutput()}
                      aria-invalid={Boolean(editErrors().output_grams)}
                      onInput={(e) => setEditOutput(e.currentTarget.value)}
                    />
                    <Show when={editErrors().output_grams}>
                      <p class={styles.error} role="alert">{editErrors().output_grams}</p>
                    </Show>
                  </div>

                  <div class={styles.field}>
                    <label for="edit-dish-image">Изображение</label>
                    <input
                      id="edit-dish-image"
                      type="text"
                      value={editImage()}
                      onInput={(e) => setEditImage(e.currentTarget.value)}
                    />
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
        open={dishesToDelete().length > 0}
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
                Удалить выбранные блюда ({dishesToDelete().length})?
              </AlertDialog.Description>
              <ul class={styles.confirmationList}>
                <For each={dishesToDelete()}>
                  {(d) => <li>{d.name}</li>}
                </For>
              </ul>
              <div class={styles.confirmationActions}>
                <AlertDialog.CloseButton id="cancel-dish-deletion" class={styles.secondaryButton}>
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