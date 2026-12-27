import { defineConfig } from "oxlint";

const message = "Import from the feature itself. Its index.ts lists what other features can use.";
const intoFeature = { regex: "/features/[^/]+/.+", message };
const intoNeighbor = { regex: "^(\\.\\./)+[^./][^/]*/.+", message };

export default defineConfig({
  plugins: ["typescript"],
  categories: {
    correctness: "error",
  },
  rules: {
    "no-restricted-imports": ["error", { patterns: [intoFeature] }],
  },
  overrides: [
    {
      files: ["src/features/**"],
      rules: {
        "no-restricted-imports": ["error", { patterns: [intoNeighbor] }],
      },
    },
    {
      files: ["tests/**"],
      rules: {
        "no-restricted-imports": "off",
      },
    },
  ],
});
