// 產生 OpenShip 圖示（512×512 PNG）：藍色圓角方塊上一個白色向上箭頭，代表「發布」。
// 不依賴任何套件，直接寫 PNG。用法：node make-icon.mjs <輸出檔>
import { writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';

const N = 512;
const px = Buffer.alloc(N * N * 4);
const tint = [59, 130, 246];

function inRoundedSquare(x, y, r = 112) {
  const cx = Math.min(Math.max(x, r), N - 1 - r);
  const cy = Math.min(Math.max(y, r), N - 1 - r);
  return (x - cx) ** 2 + (y - cy) ** 2 <= r * r;
}
function inArrow(x, y) {
  const head = y >= 120 && y <= 270 && Math.abs(x - 256) <= (y - 120) * 0.9;
  const shaft = y > 250 && y <= 392 && Math.abs(x - 256) <= 40;
  return head || shaft;
}
// 4×4 超取樣做邊緣抗鋸齒
for (let y = 0; y < N; y++) {
  for (let x = 0; x < N; x++) {
    let bg = 0, fg = 0;
    for (let sy = 0; sy < 4; sy++) for (let sx = 0; sx < 4; sx++) {
      const fx = x + (sx + 0.5) / 4, fy = y + (sy + 0.5) / 4;
      if (inRoundedSquare(fx, fy)) { bg++; if (inArrow(fx, fy)) fg++; }
    }
    const i = (y * N + x) * 4, a = bg / 16, w = bg ? fg / bg : 0;
    px[i] = Math.round(tint[0] + (255 - tint[0]) * w);
    px[i + 1] = Math.round(tint[1] + (255 - tint[1]) * w);
    px[i + 2] = Math.round(tint[2] + (255 - tint[2]) * w);
    px[i + 3] = Math.round(a * 255);
  }
}
const raw = Buffer.alloc((N * 4 + 1) * N);
for (let y = 0; y < N; y++) px.copy(raw, y * (N * 4 + 1) + 1, y * N * 4, (y + 1) * N * 4);

const crcTable = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
const crc = (buf) => { let c = 0xffffffff; for (const b of buf) c = crcTable[(c ^ b) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
function chunk(type, data) {
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type), data]);
  const c = Buffer.alloc(4); c.writeUInt32BE(crc(td));
  return Buffer.concat([len, td, c]);
}
const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(N, 0); ihdr.writeUInt32BE(N, 4); ihdr[8] = 8; ihdr[9] = 6;
writeFileSync(process.argv[2], Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
  chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0)),
]));
