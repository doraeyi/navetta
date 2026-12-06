// 讀 `openship site` 產生的 site.json。
// workflow 用 OPENSHIP_SITE_JSON 指定路徑；本機開發沒設定時用範例資料。
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

// 用目前目錄算路徑：Astro build 會把這個檔案打包到別處，import.meta.url 不可靠。
const SAMPLE = resolve(process.cwd(), 'src/data/site.sample.json');

export function loadSiteData(path = process.env.OPENSHIP_SITE_JSON) {
  const file = path || SAMPLE;
  const data = JSON.parse(readFileSync(file, 'utf8'));
  if (!data?.app?.name || !data?.latest?.version) {
    throw new Error(`${file} 缺少 app.name 或 latest.version，請用 openship site 產生`);
  }
  return data;
}
