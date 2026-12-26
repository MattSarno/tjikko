import type { Component } from "svelte";
import { homePage } from "./features/home";
import { NotFoundPage } from "./features/routing";

const pages = [homePage];

export function findPage(path: string): Component {
  const page = pages.find((page) => page.path === path);

  return page?.default ?? NotFoundPage;
}
