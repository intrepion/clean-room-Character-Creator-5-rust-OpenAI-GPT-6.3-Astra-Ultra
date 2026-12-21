import { defineConfig } from 'astro/config';
export default defineConfig({
  base: process.env.BASE_PATH || '/',
  output: 'static',
  trailingSlash: 'always',
  devToolbar: { enabled: false },
});
