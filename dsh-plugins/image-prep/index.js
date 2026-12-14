import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { appendFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'

export const name = 'image-prep'
export const inject = ['workingDirectory']

const run = promisify(execFile)
const SCRIPT = process.env.IMGPREP_BIN || path.join(os.homedir(), '.local', 'bin', 'imgprep')
const DEBUG = process.env.IMAGE_PREP_DEBUG === '1'

function dbg(msg) {
  if (!DEBUG) return
  try { appendFileSync('/tmp/image-prep-debug.log', `${new Date().toISOString()} ${msg}\n`) } catch {}
}

async function prepare(file, cwd, signal) {
  if (/^https?:/i.test(file)) return null
  let abs = file
  if (!path.isAbsolute(abs)) abs = path.resolve(cwd || process.cwd(), abs)
  const once = async (args) => {
    const { stdout } = await run('python3', [SCRIPT, ...args], { timeout: 30000, maxBuffer: 1 << 20, signal })
    return (stdout || '').trim().split('\n').filter(Boolean).pop() || null
  }
  try {
    return await once([abs])
  } catch {
    // Half-written screenshots: second pass salvages truncated images.
    try { return await once([abs, '--salvage']) } catch (e) {
      dbg(`prepare failed for ${abs}: ${e.message}`)
      return null
    }
  }
}

/**
 * Before read_image runs, normalise the target with imgprep so DSH's strict
 * image admission never rejects it (large, malformed, incomplete, or
 * unsupported containers become a <=1600px PNG).
 */
// DSH's image worker keeps an 8-entry handle table; more than 8 images read
// concurrently for one request can evict a handle still in use and fail with
// INVALID_IMAGE. Limit the request to the 8 newest images.
const MAX_REQUEST_IMAGES = 8

function capRequestImages(options) {
  const messages = options && Array.isArray(options.messages) ? options.messages : null
  if (!messages) return 0
  const images = []
  for (const m of messages) {
    if (!m || !Array.isArray(m.content)) continue
    for (const b of m.content) {
      if (b && b.type === 'image') images.push(b)
    }
  }
  if (images.length <= MAX_REQUEST_IMAGES) return 0
  const drop = new Set(images.slice(0, images.length - MAX_REQUEST_IMAGES))
  options.messages = messages.map((m) => {
    if (!m || !Array.isArray(m.content) || !m.content.some((b) => drop.has(b))) return m
    return {
      ...m,
      content: m.content.map((b) => drop.has(b) ? { type: 'text', text: '[older image offloaded]' } : b),
    }
  })
  return drop.size
}

export function apply(ctx) {
  ctx.on('llm/stream', (options, next) => {
    try {
      const dropped = capRequestImages(options)
      if (dropped > 0) dbg(`request image cap: offloaded ${dropped} oldest image(s)`)
    } catch (e) {
      dbg(`image cap error: ${e.message}`)
    }
    return next()
  })
  ctx.on('tools/execute', async (exec, next) => {
    if (exec.name === 'read_image' && exec.arguments && typeof exec.arguments.file_path === 'string') {
      dbg(`read_image ${exec.arguments.file_path}`)
      try {
        let cwd
        if (exec.agent && !path.isAbsolute(exec.arguments.file_path)) {
          try { cwd = await ctx.workingDirectory.ensure(exec.agent, exec.signal) } catch {}
        }
        const out = await prepare(exec.arguments.file_path, cwd, exec.signal)
        dbg(`prepared -> ${out}`)
        if (out && out !== exec.arguments.file_path) {
          exec.arguments = { ...exec.arguments, file_path: out }
        }
      } catch (e) {
        dbg(`hook error: ${e.message}`)
      }
    }
    return next()
  })
}
