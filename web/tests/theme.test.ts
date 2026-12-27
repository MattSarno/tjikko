import { expect, test } from "vitest";

const files = import.meta.glob<string>("../src/**/*.{svelte,css}", {
  query: "?raw",
  import: "default",
  eager: true,
});

const theme = files["../src/features/design-system/theme.css"];

test("components only use values the theme has", () => {
  const themeValues = new Set(theme.match(/--[\w-]+(?=:)/g));
  const missing: string[] = [];

  for (const [file, code] of Object.entries(files)) {
    for (const [, name] of code.matchAll(/var\((--[\w-]+)/g)) {
      if (!themeValues.has(name)) missing.push(`${name} in ${file}`);
    }
  }

  expect(missing).toEqual([]);
});
