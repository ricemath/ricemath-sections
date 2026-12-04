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

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.ts"],
    languageOptions: {
      parserOptions: {
        tsconfigRootDir: root,
        programs: [
          typescript.createProgram({
            rootNames: ["src/engine.ts", "src/functions.ts", "tests/dispatch.test.ts"].map((name) =>
              resolve(root, name),
            ),
            options: {
              ...typescript.getParsedCommandLineOfConfigFile(
                resolve(root, "tsconfig.json"),
                {},
                {
                  ...typescript.sys,
                  onUnRecoverableConfigFileDiagnostic: (error) => {
                    throw new Error(
                      typescript.flattenDiagnosticMessageText(error.messageText, "\n"),
                    );
                  },
                },
              ).options,
              types: ["node"],
              typeRoots: [resolve(prefix, "node_modules/@types")],
            },
          }),
        ],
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
