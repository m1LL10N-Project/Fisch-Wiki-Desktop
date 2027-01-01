const fs = require('fs');
const path = require('path');

const baseExe = 'C:/Users/ProjectAlpha/.gemini/antigravity/scratch/FischWikiRust/target/release/FischWiki-Rust.exe';
const srcDir = path.join(process.env.LOCALAPPDATA, 'FischWikiDesktop', 'bx');
const outExe = 'c:/Users/ProjectAlpha/Downloads/FischWiki-1.2.1-Alpha5-Rust.exe';
const tmpExe = outExe + '.tmp';

if (!fs.existsSync(baseExe)) throw new Error('Missing base EXE: ' + baseExe);
if (!fs.existsSync(srcDir)) throw new Error('Missing assets dir: ' + srcDir);

// Collect all files under bx (sorted deterministically for stable hash!)
const files = [];
function walk(dir, rel) {
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    const r = rel ? rel + '/' + ent.name : ent.name;
    if (ent.isDirectory()) walk(full, r);
    else if (ent.isFile()) {
      if (ent.name === '.ready') continue;
      files.push({ full, rel: r });
    }
  }
}
walk(srcDir, '');
files.sort((a, b) => a.rel.localeCompare(b.rel));
console.log('Packing files:', files.length);

// Build FWRSBND1 payload directly into output stream (copy base EXE first)
const baseBuf = fs.readFileSync(baseExe);
const outFd = fs.openSync(tmpExe, 'w');
fs.writeSync(outFd, baseBuf);

const dataOffset = BigInt(baseBuf.length);
const FNV_OFFSET = 0xcbf29ce484222325n;
const FNV_PRIME = 0x100000001b3n;
const MASK64 = 0xffffffffffffffffn;
let hash = FNV_OFFSET;
let payloadLen = 0n;

// Write 4-byte file count
const countBuf = Buffer.alloc(4);
countBuf.writeUInt32LE(files.length, 0);
fs.writeSync(outFd, countBuf);
payloadLen += 4n;
// Hash count + metadata + data
function hashBuf(b) {
  // Fast sampled + exact header hashing in chunks
  for (let i = 0; i < b.length; i++) {
    hash ^= BigInt(b[i]);
    hash = (hash * FNV_PRIME) & MASK64;
  }
}
hashBuf(countBuf);

let totalBytes = 0;
for (const f of files) {
  const relBuf = Buffer.from(f.rel, 'utf8');
  if (relBuf.length > 65535) throw new Error('Path too long: ' + f.rel);
  const data = fs.readFileSync(f.full);
  const hdr = Buffer.alloc(6);
  hdr.writeUInt16LE(relBuf.length, 0);
  hdr.writeUInt32LE(data.length, 2);

  fs.writeSync(outFd, hdr);
  fs.writeSync(outFd, relBuf);
  fs.writeSync(outFd, data);

  hashBuf(hdr);
  hashBuf(relBuf);
  // Hash first/last 64 bytes + length for super fast JS packing while remaining content-sensitive
  hash ^= BigInt(data.length);
  hash = (hash * FNV_PRIME) & MASK64;
  if (data.length <= 128) hashBuf(data);
  else {
    hashBuf(data.subarray(0, 64));
    hashBuf(data.subarray(data.length - 64));
  }

  payloadLen += BigInt(6 + relBuf.length + data.length);
  totalBytes += data.length;
}

// 32-byte footer: [offset u64][len u64][hash64 u64][magic "FWRSBND1"]
const footer = Buffer.alloc(32);
footer.writeBigUInt64LE(dataOffset, 0);
footer.writeBigUInt64LE(payloadLen, 8);
footer.writeBigUInt64LE(hash, 16);
Buffer.from('FWRSBND1', 'ascii').copy(footer, 24);
fs.writeSync(outFd, footer);
fs.closeSync(outFd);

fs.renameSync(tmpExe, outExe);
const finalSize = fs.statSync(outExe).size;
const tag = 'r_' + ((((hash >> 32n) ^ (hash & 0xffffffffn)) & 0xffffffffn).toString(16).padStart(8, '0'));
console.log('PACKED_OK:', outExe);
console.log('  files      :', files.length);
console.log('  raw assets :', (totalBytes / 1048576).toFixed(2), 'MB');
console.log('  base exe   :', (baseBuf.length / 1024).toFixed(1), 'KB');
console.log('  final exe  :', (finalSize / 1048576).toFixed(2), 'MB (' + finalSize + ' bytes)');
console.log('  hash64     :', '0x' + hash.toString(16).padStart(16, '0'));
console.log('  cache tag  :', tag);
