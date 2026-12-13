const fs = require("fs");
const path = require("path");
const zlib = require("zlib");

const S = 3;
const OUT = 256;
const W = OUT * S;

function crc32(buf) {
  let c, crc = 0xffffffff;
  for (let n = 0; n < buf.length; n++) {
    c = (crc ^ buf[n]) & 0xff;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    crc = (crc >>> 8) ^ c;
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}

function encodePNG(buf, w, h) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 4 + 1)] = 0;
    buf.copy(raw, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", zlib.deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function surface(w, h) {
  return { w, h, data: new Uint8Array(w * h * 4) };
}

function blend(px, i, r, g, b, a) {
  const inv = 1 - a;
  px[i] = Math.round(r * a + px[i] * inv);
  px[i + 1] = Math.round(g * a + px[i + 1] * inv);
  px[i + 2] = Math.round(b * a + px[i + 2] * inv);
  px[i + 3] = Math.round(255 * a + px[i + 3] * inv);
}

function roundRect(s, x0, y0, x1, y1, r, color) {
  const [cr, cg, cb, ca] = color;
  for (let y = Math.max(0, Math.floor(y0)); y < Math.min(s.h, Math.ceil(y1)); y++) {
    for (let x = Math.max(0, Math.floor(x0)); x < Math.min(s.w, Math.ceil(x1)); x++) {
      const dx = Math.max(x0 + r - x - 0.5, 0, x - (x1 - r) + 0.5);
      const dy = Math.max(y0 + r - y - 0.5, 0, y - (y1 - r) + 0.5);
      const d = Math.hypot(dx, dy);
      let cov = 1;
      if (d > r) continue;
      if (d > r - 1) cov = r - d;
      blend(s.data, (y * s.w + x) * 4, cr, cg, cb, ca * Math.min(1, cov));
    }
  }
}

function draw() {
  const s = surface(W, W);
  const pad = 20 * S;
  const r = 54 * S;

  for (let y = 0; y < W; y++) {
    for (let x = 0; x < W; x++) {
      const dx = Math.max(pad + r - x - 0.5, 0, x - (W - pad - r) + 0.5);
      const dy = Math.max(pad + r - y - 0.5, 0, y - (W - pad - r) + 0.5);
      const d = Math.hypot(dx, dy);
      let cov = 1;
      if (d > r) continue;
      if (d > r - 1.5 * S) cov = (r - d) / (1.5 * S);
      const t = (x + y) / (2 * W);
      const cr = Math.round(96 + (28 - 96) * t);
      const cg = Math.round(165 + (78 - 165) * t);
      const cb = Math.round(250 + (216 - 250) * t);
      blend(s.data, (y * W + x) * 4, cr, cg, cb, cov);
    }
  }

  const white = [255, 255, 255, 0.97];
  const soft = [255, 255, 255, 0.55];
  roundRect(s, 60 * S, 74 * S, 160 * S, 108 * S, 16 * S, soft);
  roundRect(s, 60 * S, 96 * S, 196 * S, 186 * S, 20 * S, white);
  roundRect(s, 60 * S, 118 * S, 196 * S, 186 * S, 20 * S, [255, 255, 255, 0.97]);
  return s;
}

function downsample(s, size) {
  const ratio = s.w / size;
  const out = Buffer.alloc(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let r = 0, g = 0, b = 0, a = 0, n = 0;
      const sx0 = Math.floor(x * ratio), sx1 = Math.floor((x + 1) * ratio);
      const sy0 = Math.floor(y * ratio), sy1 = Math.floor((y + 1) * ratio);
      for (let sy = sy0; sy < sy1; sy++) {
        for (let sx = sx0; sx < sx1; sx++) {
          const i = (sy * s.w + sx) * 4;
          const alpha = s.data[i + 3] / 255;
          r += s.data[i] * alpha;
          g += s.data[i + 1] * alpha;
          b += s.data[i + 2] * alpha;
          a += s.data[i + 3];
          n++;
        }
      }
      const o = (y * size + x) * 4;
      const av = a / n;
      const alpha = av / 255;
      out[o] = alpha > 0 ? Math.round(r / n / alpha) : 0;
      out[o + 1] = alpha > 0 ? Math.round(g / n / alpha) : 0;
      out[o + 2] = alpha > 0 ? Math.round(b / n / alpha) : 0;
      out[o + 3] = Math.round(av);
    }
  }
  return out;
}

function ico(pngs) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(pngs.length, 4);
  const dir = Buffer.alloc(16 * pngs.length);
  let offset = 6 + 16 * pngs.length;
  pngs.forEach((p, i) => {
    const o = i * 16;
    dir[o] = p.size >= 256 ? 0 : p.size;
    dir[o + 1] = p.size >= 256 ? 0 : p.size;
    dir[o + 2] = 0;
    dir[o + 3] = 0;
    dir.writeUInt16LE(1, o + 4);
    dir.writeUInt16LE(32, o + 6);
    dir.writeUInt32LE(p.data.length, o + 8);
    dir.writeUInt32LE(offset, o + 12);
    offset += p.data.length;
  });
  return Buffer.concat([header, dir, ...pngs.map((p) => p.data)]);
}

const art = draw();
const dir = path.join(__dirname, "..", "src-tauri", "icons");
fs.mkdirSync(dir, { recursive: true });

const big = downsample(art, 256);
fs.writeFileSync(path.join(dir, "icon.png"), encodePNG(big, 256, 256));

const sizes = [256, 64, 48, 32, 16];
const pngs = sizes.map((size) => ({
  size,
  data: encodePNG(downsample(art, size), size, size),
}));
fs.writeFileSync(path.join(dir, "icon.ico"), ico(pngs));
console.log("icons written:", fs.readdirSync(dir).join(", "));
