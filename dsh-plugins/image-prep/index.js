import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { appendFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'

export const name = 'image-prep'
export const inject = ['workingDirectory', 'attachments']

const run = promisify(execFile)
const SCRIPT = process.env.IMGPREP_BIN || path.join(os.homedir(), '.local', 'bin', 'imgprep')
const DEBUG = process.env.IMAGE_PREP_DEBUG !== '0'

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
// INVALID_IMAGE. Persistently offload the oldest images beyond 8 using DSH's
// own image/offload session event (same mechanism as compaction-image-offload).
const MAX_REQUEST_IMAGES = 8

function enforceSessionImageCap(session) {
  if (!session || !session.surface || !Array.isArray(session.surface.nodes)) return 0
  const entries = []
  let total = 0
  for (const seq of session.surface.nodes) {
    let event
    try { event = session.eventAt(seq) } catch { continue }
    if (!event || (event.type !== 'user/message' && event.type !== 'tool/result')) continue
    let message
    try { message = session.deriveEventMessage(event) } catch { continue }
    if (!message || !Array.isArray(message.content)) continue
    const retained = []
    let imageIndex = 0
    for (const block of message.content) {
      if (block && block.type === 'image') {
        if (block.offloaded !== true) retained.push(imageIndex)
        imageIndex += 1
      }
    }
    if (retained.length > 0) { entries.push({ seq, retained }); total += retained.length }
  }
  if (total <= MAX_REQUEST_IMAGES) return 0
  let need = total - MAX_REQUEST_IMAGES
  const targets = []
  for (const e of entries) {
    if (need <= 0) break
    const take = e.retained.slice(0, need)
    need -= take.length
    targets.push({ seq: e.seq, imageIndexes: take })
  }
  if (targets.length === 0) return 0
  session.append('image/offload', { targets })
  return total - MAX_REQUEST_IMAGES
}

// The image worker caches uploaded source bytes by handle (8 entries) and evicts
// the oldest handle on upload. When more than eight distinct images are in flight
// (one request, or several sessions sharing the host), an in-use handle can be
// evicted mid-pipeline and Sharp reports "image worker: source bytes are no longer
// available" as INVALID_IMAGE. Re-upload and re-run the pipeline on that error.
const IMAGE_METHODS = ['validateImage', 'saveImage', 'saveImages', 'readImage', 'readImageRequest']
function patchAttachmentRetries(store) {
  if (!store || store.__imageRetryPatched) return
  store.__imageRetryPatched = true
  for (const method of IMAGE_METHODS) {
    const original = store[method]
    if (typeof original !== 'function') continue
    store[method] = async function retried(...args) {
      let last
      for (let attempt = 1; attempt <= 5; attempt += 1) {
        try {
          return await original.apply(this, args)
        } catch (error) {
          last = error
          if (error?.code !== 'INVALID_IMAGE') throw error
          dbg(`retry ${method} #${attempt}: ${error.message} | ${error.cause?.message ?? ''}`)
          await new Promise((resolve) => setTimeout(resolve, 30 * attempt))
        }
      }
      throw last
    }
  }
}

export function apply(ctx) {
  try {
    patchAttachmentRetries(ctx.attachments)
  } catch (e) {
    dbg(`attachment retry patch failed: ${e.message}`)
  }
  ctx.on('agent/pre-step', async ({ agent }, next) => {
    try {
      if (agent && agent.session) {
        const dropped = enforceSessionImageCap(agent.session)
        if (dropped > 0) dbg(`session image cap: offloaded ${dropped} oldest image(s)`)
      }
    } catch (e) {
      dbg(`session image cap error: ${e.message}`)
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
