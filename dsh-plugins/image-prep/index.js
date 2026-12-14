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
export function apply(ctx) {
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
