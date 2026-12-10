import { defineConfig } from 'astro/config';

// workflow 會用環境變數告訴我們網址與路徑前綴，例如
// NAVETTA_SITE_URL=https://user.github.io/repo、NAVETTA_BASE=/repo/
const siteUrl = process.env.NAVETTA_SITE_URL || 'http://localhost:4321';
const base = process.env.NAVETTA_BASE || '/';

export default defineConfig({
  site: new URL(siteUrl).origin,
  base,
  output: 'static',
  trailingSlash: 'ignore',
  build: { assets: '_site' },
});
