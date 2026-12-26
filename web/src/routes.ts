import type { Component } from "svelte";
import { SignInPage, signInPath } from "./features/accounts";
import { HomePage, homePath } from "./features/home";
import { NotFoundPage } from "./features/routing";

const pages: Record<string, Component> = {
  [homePath]: HomePage,
  [signInPath]: SignInPage,
};

export function findPage(path: string): Component {
  return pages[path] ?? NotFoundPage;
}
