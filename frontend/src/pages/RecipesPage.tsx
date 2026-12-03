import { createSignal, For, Show, type JSX } from "solid-js";
import { AlertDialog } from "@kobalte/core/alert-dialog";
import { Content as DialogContent, Dialog } from "@kobalte/core/dialog";
import { FiEdit2, FiPlus, FiSave, FiTrash2, FiX } from "solid-icons/fi";
import styles from "./ProductsPage.module.css";

export interface Recipe {
  id: string;
  dish_name: string;
  cooking_time_min: number;
  technology: string;
  created_at: string;
  updated_at: string | null;
  deleted_at: string | null;
}

interface FormErrors {
  dish_name?: string;
  cooking_time_min?: string;
  technology?: string;
}

const initialRecipes: Recipe[] = [
  {
    id: "mock-recipe-1",
    dish_name: "Курица с рисом",
    cooking_time_min: 35,
    technology: "Обжарить филе, отварить рис и соединить",
    created_at: "2026-09-25T11:00:00.000Z",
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
  if (!value) {
    return "Не указано";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return "Некорректная дата";
  }
  return dateFormatter.format(date);
}

export function RecipesPage(): JSX.Element {
  const [recipes, setRecipes] = createSignal<Recipe[]>(initialRecipes);
  const [dishNameInput, setDishNameInput] = createSignal("");
  const [timeInput, setTimeInput] = createSignal("");
  const [techInput, setTechInput] = createSignal("");
  const [feedback, setFeedback] = createSignal("");
  const [errors, setErrors] = createSignal<FormErrors>({});

  const [editingId, setEditingId] = createSignal<string | null>(null);
  const [editDishName, setEditDishName] = createSignal("");
  const [editTime, setEditTime] = createSignal("");
  const [editTech, setEditTech] = createSignal("");
  const [editErrors, setEditErrors] = createSignal<FormErrors>({});
  let editButtonId = "";

  const [selectedIds, setSelectedIds] = createSignal<string[]>([]);
  const [recipesToDelete, setRecipesToDelete] = createSignal<Recipe[]>([]);

  function validate(
    rawDish: string,
    rawTime: string,
    rawTech: string
  ): {
    errors: FormErrors;
    values?: { dish_name: string; cooking_time_min: number; technology: string };
  } {
    const nextErrors: FormErrors = {};
    const dish_name = rawDish.trim();
    const cooking_time_min = Number(rawTime.trim());
    const technology = rawTech.trim();

    if (dish_name.length < 3 || dish_name.length > 256) {
      nextErrors.dish_name = "Название блюда должно быть от 3 до 256 символов.";
    }
    if (
      rawTime.trim() === "" ||
      !Number.isInteger(cooking_time_min) ||
      cooking_time_min <= 0
    ) {
      nextErrors.cooking_time_min = "Время должно быть целым числом больше 0.";
    }
    if (technology.length < 3 || technology.length > 512) {
      nextErrors.technology = "Опишите технологию (от 3 символов).";
    }

    if (Object.keys(nextErrors).length > 0) {
      return { errors: nextErrors };
    }

    return {
      errors: {},
      values: { dish_name, cooking_time_min, technology },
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
    const selected = recipes().filter((r) => selectedIds().includes(r.id));
    if (selected.length === 0) return;
    setFeedback("");
    setRecipesToDelete(selected);
  }

  function cancelDeletion(): void {
    setRecipesToDelete([]);
  }

  function confirmDeletion(): void {
    const pending = recipesToDelete();
    if (pending.length === 0) return;
    const ids = pending.map((r) => r.id);

    setRecipes((curr) => curr.filter((r) => !ids.includes(r.id)));
    setSelectedIds((curr) => curr.filter((id) => !ids.includes(id)));
    setFeedback(`Удалено записей: ${pending.length}.`);
    setRecipesToDelete([]);
  }

  function addRecipe(event: SubmitEvent): void {
    event.preventDefault();
    setFeedback("");

    const check = validate(dishNameInput(), timeInput(), techInput());
    setErrors(check.errors);
    if (!check.values) return;

    const newRecipe: Recipe = {
      id: crypto.randomUUID(),
      ...check.values,
      created_at: new Date().toISOString(),
      updated_at: null,
      deleted_at: null,
    };

    setRecipes((curr) => [...curr, newRecipe]);
    setDishNameInput("");
    setTimeInput("");
    setTechInput("");
    setFeedback("Рецепт добавлен.");
  }

  function startEditing(recipe: Recipe): void {
    editButtonId = `edit-recipe-${recipe.id}`;
    setEditDishName(recipe.dish_name);
    setEditTime(String(recipe.cooking_time_min));
    setEditTech(recipe.technology);
    setEditErrors({});
    setFeedback("");
    setEditingId(recipe.id);
  }

  function closeEditor(): void {
    setEditingId(null);
    setEditErrors({});
  }

  function saveRecipe(event: SubmitEvent): void {
    event.preventDefault();
    const id = editingId();
    if (!id) return;

    const check = validate(editDishName(), editTime(), editTech());
    setEditErrors(check.errors);
    if (!check.values) return;

    setRecipes((curr) =>
      curr.map((r) =>
        r.id === id
          ? {
              ...r,
              ...check.values!,
              updated_at: new Date().toISOString(),
            }
          : r
      )
    );
    setFeedback("Изменения сохранены.");
    closeEditor();
  }

  return (
    <section class={styles.page} aria-labelledby="recipes-title">
      <h1 id="recipes-title">Рецепты</h1>
      <p class={styles.counter}>Всего рецептов: {recipes().length}</p>

      <form class={styles.form} onSubmit={addRecipe} noValidate>
        <h2>Новый рецепт</h2>

        <div class={styles.fields}>
          <div class={styles.field}>
            <label for="recipe-dish">Блюдо</label>
            <input
              id="recipe-dish"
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
            <label for="recipe-time">Время готовки, мин</label>
            <input
              id="recipe-time"
              type="number"
              min="1"
              step="1"
              value={timeInput()}
              aria-invalid={Boolean(errors().cooking_time_min)}
              onInput={(e) => setTimeInput(e.currentTarget.value)}
            />
            <Show when={errors().cooking_time_min}>
              <p class={styles.error} role="alert">{errors().cooking_time_min}</p>
            </Show>
          </div>

          <div class={styles.field}>
            <label for="recipe-tech">Технология</label>
            <input
              id="recipe-tech"
              type="text"
              value={techInput()}
              aria-invalid={Boolean(errors().technology)}
              onInput={(e) => setTechInput(e.currentTarget.value)}
            />
            <Show when={errors().technology}>
              <p class={styles.error} role="alert">{errors().technology}</p>
            </Show>
          </div>
        </div>

        <div class={styles.formActions}>
          <button type="submit" class={styles.primaryButton}>
            <FiPlus size={18} aria-hidden="true" />
            Добавить рецепт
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
          id="delete-selected-recipes"
          type="button"
          class={styles.dangerButton}
          disabled={selectedIds().length === 0}
          onClick={requestDeletion}
        >
          <FiTrash2 size={18} aria-hidden="true" />
          Удалить выбранные
        </button>
      </div>

      <Show when={recipes().length > 0} fallback={<p>Рецептов пока нет.</p>}>
        <div class={styles.tableScroll}>
          <table class={styles.table} aria-label="Список рецептов">
            <thead>
              <tr>
                <th scope="col" class={styles.selectionColumn}>Выбор</th>
                <th scope="col">Блюдо</th>
                <th scope="col" class={styles.amount}>Время</th>
                <th scope="col">Технология</th>
                <th scope="col">Создано</th>
                <th scope="col">Обновлено</th>
                <th scope="col" class={styles.actionsHeading}>Действия</th>
              </tr>
            </thead>
            <tbody>
              <For each={recipes()}>
                {(recipe) => (
                  <tr data-selected={selectedIds().includes(recipe.id)}>
                    <td class={styles.selectionColumn}>
                      <label class={styles.selectionControl}>
                        <input
                          type="checkbox"
                          checked={selectedIds().includes(recipe.id)}
                          onChange={(e) =>
                            toggleSelection(recipe.id, e.currentTarget.checked)
                          }
                          aria-label={`Выбрать рецепт: ${recipe.dish_name}`}
                        />
                      </label>
                    </td>
                    <td>{recipe.dish_name}</td>
                    <td class={styles.amount}>{recipe.cooking_time_min} мин</td>
                    <td>{recipe.technology}</td>
                    <td>{formatDate(recipe.created_at)}</td>
                    <td>{formatDate(recipe.updated_at)}</td>
                    <td>
                      <div class={styles.rowActions}>
                        <button
                          id={`edit-recipe-${recipe.id}`}
                          type="button"
                          class={styles.iconButton}
                          onClick={() => startEditing(recipe)}
                          aria-label={`Изменить рецепт: ${recipe.dish_name}`}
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
                  Редактирование рецепта
                </Dialog.Title>
                <Dialog.CloseButton class={styles.dialogClose} aria-label="Закрыть">
                  <FiX size={20} aria-hidden="true" />
                </Dialog.CloseButton>
              </div>

              <form onSubmit={saveRecipe} noValidate>
                <div class={styles.editFields}>
                  <div class={styles.field}>
                    <label for="edit-recipe-dish">Блюдо</label>
                    <input
                      id="edit-recipe-dish"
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
                    <label for="edit-recipe-time">Время готовки, мин</label>
                    <input
                      id="edit-recipe-time"
                      type="number"
                      min="1"
                      step="1"
                      value={editTime()}
                      aria-invalid={Boolean(editErrors().cooking_time_min)}
                      onInput={(e) => setEditTime(e.currentTarget.value)}
                    />
                    <Show when={editErrors().cooking_time_min}>
                      <p class={styles.error} role="alert">{editErrors().cooking_time_min}</p>
                    </Show>
                  </div>

                  <div class={styles.field}>
                    <label for="edit-recipe-tech">Технология</label>
                    <input
                      id="edit-recipe-tech"
                      type="text"
                      value={editTech()}
                      aria-invalid={Boolean(editErrors().technology)}
                      onInput={(e) => setEditTech(e.currentTarget.value)}
                    />
                    <Show when={editErrors().technology}>
                      <p class={styles.error} role="alert">{editErrors().technology}</p>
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
        open={recipesToDelete().length > 0}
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
                Удалить выбранные рецепты ({recipesToDelete().length})?
              </AlertDialog.Description>
              <ul class={styles.confirmationList}>
                <For each={recipesToDelete()}>
                  {(r) => <li>{r.dish_name}</li>}
                </For>
              </ul>
              <div class={styles.confirmationActions}>
                <AlertDialog.CloseButton id="cancel-recipe-deletion" class={styles.secondaryButton}>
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