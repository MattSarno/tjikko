import { parse } from "svelte/compiler";
import { expect, test } from "vitest";

const COMPONENTS = import.meta.glob<string>("../src/**/*.svelte", {
  query: "?raw",
  import: "default",
  eager: true,
});

test("no component uses a non-null assertion", () => {
  expect(Object.keys(COMPONENTS)).not.toHaveLength(0);

  for (const [path, source] of Object.entries(COMPONENTS)) {
    const syntax = JSON.stringify(parse(source, { modern: true }));
    expect(syntax.includes('"type":"TSNonNullExpression"'), path).toBe(false);
  }
});
