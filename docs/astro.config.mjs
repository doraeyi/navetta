import { defineConfig } from 'astro/config';

// 部署在 https://<owner>.github.io/navetta/ 時 DOCS_BASE=/navetta/
export default defineConfig({
  site: process.env.DOCS_SITE || 'https://doraeyi.github.io',
  base: process.env.DOCS_BASE || '/',
  output: 'static',
});
