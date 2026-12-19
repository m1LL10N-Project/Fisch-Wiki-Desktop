const fs = require('fs');
const path = require('path');

/**
 * Repack modified web assets into an existing FischWiki desktop .exe bundle (PE RCDATA 101).
 * Usage:
 *   node tools/repack_exe.js <base.exe> <out.exe> <oldCacheVer> <newCacheVer>
 * Example:
 *   node tools/repack_exe.js base.exe FischWiki-1.2.1-Alpha2-all.exe 41 42
 */
const [, , srcExe, dstExe, oldVer = '41', newVer = '42'] = process.argv;
if (!srcExe || !dstExe) {
  console.error('Usage: node tools/repack_exe.js <base.exe> <out.exe> [oldCacheVer] [newCacheVer]');
  process.exit(1);
}

const rootDir = path.resolve(__dirname, '..');
const webDir = path.join(rootDir, 'web');
const galDir = path.join(rootDir, 'assets', 'rod-gallery');

const overrides = new Map([
  ['index.html', fs.readFileSync(path.join(webDir, 'index.html'))],
  ['home.js', fs.readFileSync(path.join(webDir, 'home.js'))],
  ['wiki.css', fs.readFileSync(path.join(webDir, 'wiki.css'))],
  ['app.js', fs.readFileSync(path.join(webDir, 'app.js'))],
]);

const additions = new Map();
for (const fn of ['rod_idle.png', 'rod_held_front.png', 'rod_held_back.png']) {
  const full = path.join(galDir, fn);
  if (fs.existsSync(full)) additions.set('media\\' + fn, fs.readFileSync(full));
}

const buf = Buffer.from(fs.readFileSync(srcExe));

const peOff = buf.readUInt32LE(0x3C);
const numSec = buf.readUInt16LE(peOff + 6);
const optSize = buf.readUInt16LE(peOff + 20);
const secOff = peOff + 24 + optSize;
let rsrc = null;
for (let i = 0; i < numSec; i++) {
  const o = secOff + i * 40;
  const name = buf.subarray(o, o + 8).toString('ascii').replace(/\0+$/, '');
  if (name === '.rsrc') {
    rsrc = {
      va: buf.readUInt32LE(o + 12),
      rsize: buf.readUInt32LE(o + 16),
      roff: buf.readUInt32LE(o + 20),
    };
  }
}
if (!rsrc) throw new Error('.rsrc section not found');

let rc101EntryOff = -1;
let rc101FileOff = -1;
let rc101Size = -1;
let nextResOff = buf.length;

function walk(off, p = '') {
  const n = buf.readUInt16LE(rsrc.roff + off + 12) + buf.readUInt16LE(rsrc.roff + off + 14);
  for (let i = 0; i < n; i++) {
    const eo = rsrc.roff + off + 16 + i * 8;
    const id = buf.readUInt32LE(eo);
    const d = buf.readUInt32LE(eo + 4);
    const nextP = p ? p + '/' + id : '' + id;
    if (d & 0x80000000) walk(d & 0x7fffffff, nextP);
    else {
      const e = rsrc.roff + d;
      const rva = buf.readUInt32LE(e);
      const sz = buf.readUInt32LE(e + 4);
      const foff = rsrc.roff + (rva - rsrc.va);
      if (nextP === '10/101/1033') {
        rc101EntryOff = e;
        rc101Size = sz;
        rc101FileOff = foff;
      } else if (foff > rc101FileOff && rc101FileOff >= 0) {
        nextResOff = Math.min(nextResOff, foff);
      }
    }
  }
}
walk(0);
if (rc101EntryOff < 0) throw new Error('RCDATA 101 not found');
// Recompute exact next resource offset strictly after rc101FileOff
nextResOff = buf.length;
function findNext(off) {
  const n = buf.readUInt16LE(rsrc.roff + off + 12) + buf.readUInt16LE(rsrc.roff + off + 14);
  for (let i = 0; i < n; i++) {
    const eo = rsrc.roff + off + 16 + i * 8;
    const d = buf.readUInt32LE(eo + 4);
    if (d & 0x80000000) findNext(d & 0x7fffffff);
    else {
      const rva = buf.readUInt32LE(rsrc.roff + d);
      const foff = rsrc.roff + (rva - rsrc.va);
      if (foff > rc101FileOff) nextResOff = Math.min(nextResOff, foff);
    }
  }
}
findNext(0);

const chunks = [];
const seenNames = new Set();
let pos = rc101FileOff;
const end = rc101FileOff + rc101Size;
let count = 0;

while (pos + 8 <= end) {
  const nameLen = buf.readUInt32LE(pos);
  const dataLen = buf.readUInt32LE(pos + 4);
  if (nameLen === 0) break;
  const nameBuf = buf.subarray(pos + 8, pos + 8 + nameLen);
  const name = nameBuf.toString('utf8');
  let data = buf.subarray(pos + 8 + nameLen, pos + 8 + nameLen + dataLen);
  if (overrides.has(name)) data = overrides.get(name);
  else if (additions.has(name)) data = additions.get(name);
  seenNames.add(name);
  const hdr = Buffer.allocUnsafe(8);
  hdr.writeUInt32LE(nameLen, 0);
  hdr.writeUInt32LE(data.length, 4);
  chunks.push(hdr, nameBuf, data);
  pos += 8 + nameLen + dataLen;
  count++;
}
if (pos !== end) throw new Error('Bundle parse mismatch: pos=' + pos + ' end=' + end);

for (const [name, data] of additions) {
  if (seenNames.has(name)) continue;
  const nameBuf = Buffer.from(name, 'utf8');
  const hdr = Buffer.allocUnsafe(8);
  hdr.writeUInt32LE(nameBuf.length, 0);
  hdr.writeUInt32LE(data.length, 4);
  chunks.push(hdr, nameBuf, data);
  count++;
}

const newBundle = Buffer.concat(chunks);
const maxSpace = nextResOff - rc101FileOff;
if (newBundle.length > maxSpace) {
  throw new Error(`New bundle (${newBundle.length}) exceeds available space (${maxSpace})`);
}

newBundle.copy(buf, rc101FileOff);
buf.fill(0, rc101FileOff + newBundle.length, nextResOff);
buf.writeUInt32LE(newBundle.length, rc101EntryOff + 4);

if (oldVer.length !== newVer.length) {
  throw new Error('oldCacheVer and newCacheVer must have the same character length');
}
const oldTag = Buffer.from('FischWikiDesktop\\' + oldVer, 'utf16le');
const newTag = Buffer.from('FischWikiDesktop\\' + newVer, 'utf16le');
const tagOff = buf.indexOf(oldTag);
if (tagOff < 0) throw new Error(`Extraction tag FischWikiDesktop\\${oldVer} not found`);
newTag.copy(buf, tagOff);

fs.writeFileSync(dstExe, buf);
console.log(`Done! Entries=${count}, bundleSize=${newBundle.length}, headroom=${maxSpace - newBundle.length} bytes, cacheDir=${oldVer}->${newVer}`);
console.log(`Output: ${dstExe}`);
