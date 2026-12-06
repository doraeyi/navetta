import { defineConfig } from 'astro/config';

// 部署在 https://<owner>.github.io/openship/ 時 DOCS_BASE=/openship/
export default defineConfig({
  site: process.env.DOCS_SITE || 'https://doraeyi.github.io',
  base: process.env.DOCS_BASE || '/',
  output: 'static',
});
