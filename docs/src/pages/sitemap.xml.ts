// 文件站的 sitemap：列出中英文每一頁，並標出彼此的語言版本，給搜尋引擎用。
import type { APIRoute } from 'astro';

const pages = import.meta.glob('./{zh-TW,en}/**/*.md');

export const GET: APIRoute = ({ site }) => {
  const base = import.meta.env.BASE_URL.replace(/\/$/, '');
  const origin = site ?? new URL('https://doraeyi.github.io');
  // ./zh-TW/dev/getting-started.md → dev/getting-started/；./zh-TW/index.md → 空字串
  const slugs = new Set(
    Object.keys(pages).map((p) => p.replace(/^\.\/(zh-TW|en)\//, '').replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '/')),
  );
  const url = (lang: string, slug: string) => new URL(`${base}/${lang}/${slug}`, origin).href;
  const entries = [...slugs].sort().flatMap((slug) =>
    ['zh-TW', 'en'].map(
      (lang) => `  <url>
    <loc>${url(lang, slug)}</loc>
    <xhtml:link rel="alternate" hreflang="zh-TW" href="${url('zh-TW', slug)}"/>
    <xhtml:link rel="alternate" hreflang="en" href="${url('en', slug)}"/>
    <xhtml:link rel="alternate" hreflang="x-default" href="${url('en', slug)}"/>
  </url>`,
    ),
  );
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${entries.join('\n')}
</urlset>
`;
  return new Response(xml, { headers: { 'content-type': 'application/xml; charset=utf-8' } });
};
