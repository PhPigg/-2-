/* @refresh reload */
import { render } from "solid-js/web";
import { Route, Router } from "@solidjs/router";
import Root from "./Root";
import { DishesPage } from "./pages/DishesPage";
import { ProductsPage } from "./pages/ProductsPage";
import { RecipesPage } from "./pages/RecipesPage";
import { CookingsPage } from "./pages/CookingsPage";

const root: HTMLElement | null = document.getElementById("root");

if (root === null) {
  throw new Error("Root element not found.");
}

render(
  () => (
    <Router root={Root}>
      <Route path="/" component={DishesPage} />
      <Route path="/dishes" component={DishesPage} />
      <Route path="/products" component={ProductsPage} />
      <Route path="/recipes" component={RecipesPage} />
      <Route path="/cookings" component={CookingsPage} />
    </Router>
  ),
  root
);