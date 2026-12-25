/** @type {import('stylelint').Config} */
export default {
  extends: ["stylelint-config-standard", "stylelint-config-html/svelte"],
  rules: {
    // Tailwind's import must stay a plain string.
    "import-notation": "string",
    // Tailwind CSS directives and functions.
    "at-rule-no-unknown": [
      true,
      {
        ignoreAtRules: [
          "theme",
          "source",
          "utility",
          "variant",
          "custom-variant",
          "apply",
          "reference",
          "config",
          "plugin",
          "tailwind",
        ],
      },
    ],
    "at-rule-prelude-no-invalid": [
      true,
      { ignoreAtRules: ["apply", "source", "variant", "custom-variant"] },
    ],
    "declaration-property-value-no-unknown": [
      true,
      {
        ignoreProperties: { "/.+/": ["/--(alpha|spacing)\\(/", "/theme\\(/"] },
      },
    ],
    "function-no-unknown": [
      true,
      { ignoreFunctions: ["theme", "--alpha", "--spacing"] },
    ],
    // WebKit on iOS only supports the prefixed property.
    "property-no-vendor-prefix": [
      true,
      { ignoreProperties: ["-webkit-text-size-adjust"] },
    ],
    // Svelte's `:global` escape hatch is not standard CSS.
    "selector-pseudo-class-no-unknown": [
      true,
      { ignorePseudoClasses: ["global"] },
    ],
  },
};
