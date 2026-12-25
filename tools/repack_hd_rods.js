const fs = require('fs');
const path = require('path');

const srcExe = 'c:/Users/ProjectAlpha/Downloads/FischWiki-1.2.1-Alpha3-v215-sharp.exe';
const dstExe = 'c:/Users/ProjectAlpha/Downloads/FischWiki-1.2.1-Alpha3-v215-hd-all.exe';
const tmpExe = dstExe + '.tmp';
const updDir = 'C:/Users/ProjectAlpha/.gemini/antigravity/brain/fbccc619-4bf3-4148-a743-3301f25d8e29/scratch/upd_ext';
const hdWebpDir = 'C:/Users/ProjectAlpha/.gemini/antigravity/brain/fbccc619-4bf3-4148-a743-3301f25d8e29/scratch/hd_rods_webp';
const urlsMap = JSON.parse(fs.readFileSync('C:/Users/ProjectAlpha/.gemini/antigravity/brain/fbccc619-4bf3-4148-a743-3301f25d8e29/scratch/hd_rods_urls.json', 'utf8'));

const overrides = new Map([
  ['index.html', fs.readFileSync(path.join(updDir, 'index.html'))],
  ['app.js', fs.readFileSync(path.join(updDir, 'app.js'))],
  ['wiki.css', fs.readFileSync(path.join(updDir, 'wiki.css'))],
  ['rodWikiAll.js', fs.readFileSync(path.join(updDir, 'rodWikiAll.js'))],
]);
let hdCount = 0;
for (const [id, info] of Object.entries(urlsMap)) {
  const fp = path.join(hdWebpDir, id + '.webp');
  if (!fs.existsSync(fp)) continue;
  const key = info.rel.replace(/\//g, '\\');
  overrides.set(key, fs.readFileSync(fp));
  hdCount++;
}
console.log('Loaded overrides:', overrides.size, '(HD rod WebPs:', hdCount, ')');

const align = (v, a) => Math.ceil(v / a) * a;
const srcBuf = Buffer.from(fs.readFileSync(srcExe));

const peOff = srcBuf.readUInt32LE(0x3C);
const numSec = srcBuf.readUInt16LE(peOff + 6);
const optSize = srcBuf.readUInt16LE(peOff + 20);
const optOff = peOff + 24;
const magic = srcBuf.readUInt16LE(optOff);
if (magic !== 0x20b) throw new Error('Expected PE32+');
const secAlign = srcBuf.readUInt32LE(optOff + 32);
const fileAlign = srcBuf.readUInt32LE(optOff + 36);
const ddOff = optOff + 112;
const secOff = optOff + optSize;

let rsrcHdrOff = -1, relocHdrOff = -1;
const secs = [];
for (let i = 0; i < numSec; i++) {
  const o = secOff + i * 40;
  const name = srcBuf.subarray(o, o + 8).toString('ascii').replace(/\0+$/, '');
  const s = { o, name, vsize: srcBuf.readUInt32LE(o + 8), va: srcBuf.readUInt32LE(o + 12), rsize: srcBuf.readUInt32LE(o + 16), roff: srcBuf.readUInt32LE(o + 20) };
  secs.push(s);
  if (name === '.rsrc') rsrcHdrOff = o;
  if (name === '.reloc') relocHdrOff = o;
}
const rsrc = secs.find(s => s.name === '.rsrc');
const reloc = secs.find(s => s.name === '.reloc');
if (!rsrc || !reloc || secs[secs.length - 1] !== reloc || secs[secs.length - 2] !== rsrc) {
  throw new Error('Unexpected section order!');
}

let rc101EntryOff = -1, rc101FileOff = -1, rc101Size = -1;
let vsEntryOff = -1, vsFileOff = -1, vsSize = -1;
function walk(off, p = '') {
  const n = srcBuf.readUInt16LE(rsrc.roff + off + 12) + srcBuf.readUInt16LE(rsrc.roff + off + 14);
  for (let i = 0; i < n; i++) {
    const eo = rsrc.roff + off + 16 + i * 8, id = srcBuf.readUInt32LE(eo), d = srcBuf.readUInt32LE(eo + 4), np = p ? p + '/' + id : '' + id;
    if (d & 0x80000000) walk(d & 0x7fffffff, np);
    else if (np === '10/101/1033') {
      rc101EntryOff = rsrc.roff + d;
      rc101Size = srcBuf.readUInt32LE(rc101EntryOff + 4);
      rc101FileOff = rsrc.roff + (srcBuf.readUInt32LE(rc101EntryOff) - rsrc.va);
    } else if (np === '16/1/1033') {
      vsEntryOff = rsrc.roff + d;
      vsSize = srcBuf.readUInt32LE(vsEntryOff + 4);
      vsFileOff = rsrc.roff + (srcBuf.readUInt32LE(vsEntryOff) - rsrc.va);
    }
  }
}
walk(0);
if (rc101FileOff < 0 || vsFileOff < 0) throw new Error('Missing resource leaves');
const vsData = Buffer.from(srcBuf.subarray(vsFileOff, vsFileOff + vsSize));
if (vsData.subarray(0, 8).toString('hex') !== '2002340000005600') throw new Error('Unexpected VS_VERSION_INFO header');
const relocData = Buffer.from(srcBuf.subarray(reloc.roff, reloc.roff + reloc.rsize));

// Build new 10/101/1033 bundle
const chunks = [];
let pos = rc101FileOff, end = rc101FileOff + rc101Size, count = 0;
const replaced = new Set();
while (pos + 8 <= end) {
  const nameLen = srcBuf.readUInt32LE(pos), dataLen = srcBuf.readUInt32LE(pos + 4);
  if (!nameLen) break;
  const nameBuf = srcBuf.subarray(pos + 8, pos + 8 + nameLen);
  const name = nameBuf.toString('utf8');
  let data = srcBuf.subarray(pos + 8 + nameLen, pos + 8 + nameLen + dataLen);
  if (overrides.has(name)) { data = overrides.get(name); replaced.add(name); }
  const hdr = Buffer.allocUnsafe(8);
  hdr.writeUInt32LE(nameLen, 0);
  hdr.writeUInt32LE(data.length, 4);
  chunks.push(hdr, nameBuf, data);
  pos += 8 + nameLen + dataLen;
  count++;
}
if (pos !== end) throw new Error('Source bundle mismatch');
if (replaced.size !== overrides.size) {
  const miss = [...overrides.keys()].filter(k => !replaced.has(k));
  console.warn('Unmatched overrides:', miss.slice(0, 15));
  throw new Error(`Matched ${replaced.size}/${overrides.size}`);
}
const newBundle = Buffer.concat(chunks);
console.log('New bundle:', newBundle.length, 'bytes (delta:', (newBundle.length - rc101Size), 'bytes), entries:', count);

// Compute expanded .rsrc and relocated .reloc layout
const rsrcPrefixLen = rc101FileOff - rsrc.roff;
const newVsRelOff = align(rsrcPrefixLen + newBundle.length, 8);
const newRsrcVSize = newVsRelOff + vsData.length;
const newRsrcRawSize = align(newRsrcVSize, fileAlign);
const newRsrcEndRaw = rsrc.roff + newRsrcRawSize;
const newVsRva = rsrc.va + newVsRelOff;

const newRelocVA = align(rsrc.va + newRsrcVSize, secAlign);
const newRelocRawOff = newRsrcEndRaw;
const newSizeOfImage = align(newRelocVA + reloc.vsize, secAlign);
const totalFileLen = newRelocRawOff + relocData.length;

const out = Buffer.alloc(totalFileLen, 0);
// Copy PE headers + sections before .rsrc + .rsrc directory/icons up to rc101FileOff
srcBuf.copy(out, 0, 0, rc101FileOff);
// Write expanded 10/101/1033 bundle
newBundle.copy(out, rc101FileOff);
// Write VS_VERSION_INFO right after bundle (8-byte aligned)
vsData.copy(out, rsrc.roff + newVsRelOff);
// Write .reloc right after aligned .rsrc
relocData.copy(out, newRelocRawOff);

// Update resource data entries (10/101/1033 size, 16/1/1033 rva)
out.writeUInt32LE(newBundle.length, rc101EntryOff + 4);
out.writeUInt32LE(newVsRva, vsEntryOff);

// Update .rsrc section header & Resource Data Directory (index 2)
out.writeUInt32LE(newRsrcVSize, rsrcHdrOff + 8);
out.writeUInt32LE(newRsrcRawSize, rsrcHdrOff + 16);
out.writeUInt32LE(newRsrcVSize, ddOff + 2 * 8 + 4);

// Update .reloc section header & Base Relocation Data Directory (index 5)
out.writeUInt32LE(newRelocVA, relocHdrOff + 12);
out.writeUInt32LE(newRelocRawOff, relocHdrOff + 20);
out.writeUInt32LE(newRelocVA, ddOff + 5 * 8);

// Update SizeOfImage
out.writeUInt32LE(newSizeOfImage, optOff + 56);

// Bump FischWikiDesktop\92 -> FischWikiDesktop\93
const oldTag = Buffer.from('FischWikiDesktop\\92', 'utf16le');
const newTag = Buffer.from('FischWikiDesktop\\93', 'utf16le');
const tagOff = out.indexOf(oldTag);
if (tagOff < 0) throw new Error('FischWikiDesktop\\92 not found!');
newTag.copy(out, tagOff);

// Recompute PE checksum (clear old first, standard fold)
const csumOff = optOff + 64;
out.writeUInt32LE(0, csumOff);
let sum = 0;
for (let i = 0; i < out.length; i += 2) {
  const w = i + 1 < out.length ? out.readUInt16LE(i) : out[i];
  sum += w;
  sum = (sum & 0xFFFF) + (sum >>> 16);
}
sum = (sum & 0xFFFF) + (sum >>> 16);
out.writeUInt32LE((sum + out.length) >>> 0, csumOff);

fs.writeFileSync(tmpExe, out);

// Verify from disk
const vbuf = fs.readFileSync(tmpExe);
const vRcSize = vbuf.readUInt32LE(rc101EntryOff + 4);
const vVsRva = vbuf.readUInt32LE(vsEntryOff);
const vVsOff = rsrc.roff + (vVsRva - rsrc.va);
let vp = rc101FileOff, ve = rc101FileOff + vRcSize, vc = 0, chk = 0, bad = 0;
while (vp + 8 <= ve) {
  const nl = vbuf.readUInt32LE(vp), dl = vbuf.readUInt32LE(vp + 4);
  if (!nl) break;
  const nm = vbuf.subarray(vp + 8, vp + 8 + nl).toString('utf8');
  if (overrides.has(nm)) {
    chk++;
    if (!vbuf.subarray(vp + 8 + nl, vp + 8 + nl + dl).equals(overrides.get(nm))) { bad++; console.error('BAD:', nm); }
  }
  vp += 8 + nl + dl; vc++;
}
const report = {
  vc, exactEnd: vp === ve, checked: chk, expected: overrides.size, bad,
  dir93: vbuf.includes(newTag),
  vsIntact: vbuf.subarray(vVsOff, vVsOff + vsSize).equals(vsData),
  relocIntact: vbuf.subarray(newRelocRawOff, newRelocRawOff + relocData.length).equals(relocData),
  exeSizeMB: (vbuf.length / 1048576).toFixed(2),
  exeSizeBytes: vbuf.length,
  newSizeOfImage: '0x' + newSizeOfImage.toString(16),
  newRelocVA: '0x' + newRelocVA.toString(16),
  checksum: '0x' + vbuf.readUInt32LE(csumOff).toString(16)
};
console.log('VERIFIED:', JSON.stringify(report, null, 2));
if (bad || vp !== ve || chk !== overrides.size || !report.vsIntact || !report.relocIntact || !report.dir93) {
  throw new Error('Verification failed!');
}
if (fs.existsSync(dstExe)) fs.unlinkSync(dstExe);
fs.renameSync(tmpExe, dstExe);
console.log('SAVED VERIFIED HD EXE:', dstExe);
