import type { Component } from "svelte";
import { HomePage, homePath } from "./features/home";
import { NotFoundPage } from "./features/routing";

const pages: Record<string, Component> = {
  [homePath]: HomePage,
};

export function findPage(path: string): Component {
  return pages[path] ?? NotFoundPage;
}
