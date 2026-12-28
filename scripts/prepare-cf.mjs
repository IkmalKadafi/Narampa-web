import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const srcStatic = path.join(rootDir, 'static');
const destStatic = path.join(rootDir, 'dist', 'static');

if (!fs.existsSync(path.join(rootDir, 'dist', 'index.html'))) {
  console.error('dist/index.html tidak ditemukan. Jalankan `cargo run -- --export-static` terlebih dahulu.');
  process.exit(1);
}

fs.rmSync(destStatic, { recursive: true, force: true });
fs.cpSync(srcStatic, destStatic, { recursive: true });
console.log(`Aset statis berhasil disalin ke ${destStatic}`);
