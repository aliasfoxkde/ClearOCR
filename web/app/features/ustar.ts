// Minimal uncompressed ustar (POSIX.1-1988) writer for the PaddleOCR.js
// custom-model contract: the SDK loads model assets from an uncompressed
// ustar tar containing `inference.onnx` and `inference.yml` (matched by
// basename). Only the fields the SDK's parser reads are required, but the
// header checksum is computed correctly so the archive is a valid ustar for
// any consumer.
//
// See experiments/paddleocr/browser/make_archives.py (the validated
// prototype used Python's tarfile USTAR_FORMAT; this is the browser-side
// equivalent for artifacts already verified in the model cache).

const BLOCK_SIZE = 512;

function writeString(view: DataView, offset: number, value: string, length: number): void {
  for (let index = 0; index < length; index += 1) {
    view.setUint8(offset + index, index < value.length ? value.charCodeAt(index) : 0);
  }
}

function writeOctal(view: DataView, offset: number, value: number, length: number): void {
  // Octal, zero-padded, NUL-terminated (the SDK parses with parseInt(raw, 8)).
  const digits = value.toString(8).padStart(length - 1, "0");
  writeString(view, offset, digits, length - 1);
  view.setUint8(offset + length - 1, 0);
}

function headerBlock(name: string, size: number): Uint8Array {
  const block = new Uint8Array(BLOCK_SIZE);
  const view = new DataView(block.buffer);
  writeString(view, 0, name, 100); // name
  writeString(view, 100, "0000644 ", 8); // mode
  writeString(view, 108, "0000000 ", 8); // uid
  writeString(view, 116, "0000000 ", 8); // gid
  writeOctal(view, 124, size, 12); // size
  writeOctal(view, 136, 0, 12); // mtime
  writeString(view, 148, "        ", 8); // checksum placeholder (spaces)
  view.setUint8(156, 0x30); // typeflag: '0' regular file
  writeString(view, 157, "", 100); // linkname
  writeString(view, 257, "ustar", 6); // magic
  writeString(view, 263, "00", 2); // version
  writeString(view, 265, "clearocr", 32); // uname
  writeString(view, 297, "clearocr", 32); // gname
  // Checksum: unsigned sum of all 512 header bytes with the checksum field
  // treated as spaces, written as six octal digits + NUL + space.
  let sum = 0;
  for (let index = 0; index < BLOCK_SIZE; index += 1) sum += block[index];
  writeOctal(view, 148, sum, 8);
  return block;
}

function padToBlock(data: Uint8Array): Uint8Array {
  const remainder = data.length % BLOCK_SIZE;
  if (remainder === 0) return data;
  const padded = new Uint8Array(data.length + BLOCK_SIZE - remainder);
  padded.set(data);
  return padded;
}

/** Build an uncompressed ustar archive from name/data pairs. */
export function buildUstar(entries: { name: string; data: Uint8Array }[]): Uint8Array {
  const blocks: Uint8Array[] = [];
  for (const entry of entries) {
    blocks.push(headerBlock(entry.name, entry.data.length));
    blocks.push(padToBlock(entry.data));
  }
  // Two 512-byte zero blocks terminate the archive.
  blocks.push(new Uint8Array(BLOCK_SIZE));
  blocks.push(new Uint8Array(BLOCK_SIZE));
  const total = blocks.reduce((sum, block) => sum + block.length, 0);
  const archive = new Uint8Array(total);
  let offset = 0;
  for (const block of blocks) {
    archive.set(block, offset);
    offset += block.length;
  }
  return archive;
}