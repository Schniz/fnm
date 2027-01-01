import { mkdir, writeFile } from "node:fs/promises"
import { join } from "node:path"
import describe from "../describe.js"
import { script } from "../shellcode/script.js"
import { Bash, Zsh } from "../shellcode/shells.js"
import testCwd from "../shellcode/test-cwd.js"
import testNodeVersion from "../shellcode/test-node-version.js"

for (const shell of [Bash, Zsh]) {
  describe(shell, () => {
    test("issue #1628: use-on-cd keeps version changes inside the subshell", async () => {
      const project = join(testCwd(), "project")
      await mkdir(join(project, "nested"), { recursive: true })
      await writeFile(join(project, "package.json"), "{}")
      await writeFile(join(project, "nested", ".node-version"), "v8.11.3")

      await script(shell)
        .then(shell.env({ useOnCd: true }))
        .then(shell.call("fnm", ["install", "v8.11.3"]))
        .then(shell.call("fnm", ["install", "v12.22.12"]))
        .then(shell.call("fnm", ["use", "v12.22.12"]))
        .then(
          `(
            cd project
            ${testNodeVersion(shell, "v12.22.12")}
            cd nested
            ${testNodeVersion(shell, "v8.11.3")}
          )`,
        )
        .then(testNodeVersion(shell, "v12.22.12"))
        .execute(shell)
    })
  })
}
