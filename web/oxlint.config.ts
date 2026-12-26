import { defineConfig } from "oxlint";

export default defineConfig({
  plugins: ["typescript"],
  categories: {
    correctness: "error",
  },
  rules: {
    "no-restricted-imports": [
      "error",
      {
        patterns: [
          {
            regex: "^(\\.\\./|\\./features/)[^/]+/.+",
            message: "Import from the feature itself. Its index.ts lists what other features can use.",
          },
        ],
      },
    ],
  },
});
