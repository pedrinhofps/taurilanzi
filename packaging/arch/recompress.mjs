// Run with Node 24.22.1 and zstd 1.5.7. Only the outer frame changes.
import { zstdCompressSync, zstdDecompressSync, constants } from 'node:zlib'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
const [src, dst] = process.argv.slice(2)
const sha = buffer => createHash('sha256').update(buffer).digest('hex')
const before = readFileSync(src)
const tar = zstdDecompressSync(before)
const after = zstdCompressSync(tar, {
  params: { [constants.ZSTD_c_compressionLevel]: 17, [constants.ZSTD_c_checksumFlag]: 1 }
})
if (!zstdDecompressSync(after).equals(tar)) throw Error('Archive content changed')
writeFileSync(dst, after, { flag: 'wx' })
if (!readFileSync(dst).equals(after)) throw Error('Write mismatch')
console.log(JSON.stringify({
  node: process.version, zstd: process.versions.zstd, level: 17, tarSha256: sha(tar),
  before: { sha256: sha(before), size: before.length },
  after: { sha256: sha(after), size: after.length }
}, null, 2))
