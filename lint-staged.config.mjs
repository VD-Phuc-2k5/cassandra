export default {
  // Next.js / TypeScript
  '*.{js,jsx,ts,tsx,mjs,cjs}': ['prettier --write', 'eslint --fix'],

  // Rust
  '*.rs': ['rustfmt --edition 2021'],

  // Configuration and documentation
  '*.{json,jsonc,md,yml,yaml,css,scss,html}': ['prettier --write'],
};
