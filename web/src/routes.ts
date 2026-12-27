import type { Component } from "svelte";
import { SignInPage, signInPath } from "./features/accounts";
import { HomePage } from "./features/home";
import { NotFoundPage, homePath } from "./features/routing";

const pages: Record<string, Component> = {
  [homePath]: HomePage,
  [signInPath]: SignInPage,
};

export function findPage(path: string): Component {
  return pages[path] ?? NotFoundPage;
}
