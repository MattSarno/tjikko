import { mount } from "svelte";
import App from "./app.svelte";
import { changePagesWithoutReloading } from "./features/routing";

changePagesWithoutReloading();
mount(App, { target: document.getElementById("app")! });
