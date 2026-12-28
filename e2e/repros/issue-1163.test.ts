import { chmodSync, mkdirSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import describe from "../describe.js"
import { script } from "../shellcode/script.js"
import { Bash } from "../shellcode/shells.js"

// `$XDG_RUNTIME_DIR` / `$XDG_STATE_HOME` are the Unix lookup this issue is
// about. A mode-0555 directory is not a portable unwritable fixture on Windows.
if (process.platform !== "win32") {
  describe(Bash, () => {
    test("issue 1163: fnm env falls back when the multishell directory is not writable", async () => {
      const root = join(tmpdir(), `fnm-issue-1163-${process.pid}`)
      const locked = join(root, "locked-state")
      const cache = join(root, "cache")
      mkdirSync(locked, { recursive: true })
      mkdirSync(cache, { recursive: true })
      chmodSync(locked, 0o555)

      try {
        // Set the variables in the shell. `script` applies `extraEnvVars`
        // before the parent environment, so a host `XDG_RUNTIME_DIR` would
        // otherwise hide the fixture.
        await script(Bash)
          .then(`export XDG_RUNTIME_DIR='/dev/null/fnm-runtime'`)
          .then(`export XDG_STATE_HOME='${locked}'`)
          .then(`export XDG_CACHE_HOME='${cache}'`)
          .then(
            Bash.scriptOutputContains(
              Bash.call("fnm", ["env", "--shell", "bash"]),
              `fnm-issue-1163-${process.pid}`,
            ),
          )
          .execute(Bash)
      } finally {
        chmodSync(locked, 0o755)
      }
    })
  })
}
