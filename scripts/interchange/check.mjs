import { readFile } from 'node:fs/promises'
import { validateBytes } from 'gltf-validator'
import assert from 'node:assert/strict'

const path = process.argv[2]
const data = await readFile(path)
const { issues, info } = await validateBytes(data)
console.log(JSON.stringify({ path, issues, info }, null, 2))
assert.equal(issues.numErrors, 0)
assert.equal(issues.numWarnings, 0)
assert.ok(info.hasTextures && info.totalTriangleCount > 0)
assert.ok(info.resources.every(r => ['buffer-view', 'glb'].includes(r.storage)))
