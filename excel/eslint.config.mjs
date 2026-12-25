import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const prefix =
  process.env.RICEMATH_JS_TOOLS ?? resolve(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(resolve(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));

const config = typescript.readConfigFile(resolve(root, "tsconfig.json"), typescript.sys.readFile);
const parsed = typescript.parseJsonConfigFileContent(
  { ...config.config, include: ["src/**/*.ts", "tests/**/*.ts", "../wasm/js/sections.d.ts"] },
  typescript.sys,
  root,
  { types: ["node"], typeRoots: [resolve(prefix, "node_modules/@types")] },
);

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.mjs"],
    ...tseslint.configs.disableTypeChecked,
  },
  {
    files: ["**/*.ts"],
    languageOptions: {
      parserOptions: {
        tsconfigRootDir: root,
        programs: [typescript.createProgram(parsed.fileNames, parsed.options)],
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
