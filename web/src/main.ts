import { mount } from "svelte";
import App from "./app.svelte";
import { changePagesWithoutReloading } from "./features/routing";

changePagesWithoutReloading();
const target = document.getElementById("app");
if (target === null) throw new Error("index.html is missing its #app element");

mount(App, { target });
