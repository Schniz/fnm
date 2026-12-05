import { writeFile, mkdir } from "node:fs/promises"
import { delimiter, join } from "node:path"
import { script } from "./shellcode/script.js"
import { Bash, Fish, PowerShell, WinCmd, Zsh } from "./shellcode/shells.js"
import testCwd from "./shellcode/test-cwd.js"
import testNodeVersion from "./shellcode/test-node-version.js"
import describe from "./describe.js"

for (const shell of [Bash, Zsh, Fish, PowerShell, WinCmd]) {
  describe(shell, () => {
    test(`use on cd`, async () => {
      await mkdir(join(testCwd(), "subdir"), { recursive: true })
      await writeFile(join(testCwd(), "subdir", ".node-version"), "v12.22.12")
      await script(shell)
        .then(shell.env({ useOnCd: true }))
        .then(shell.call("fnm", ["install", "v8.11.3"]))
        .then(shell.call("fnm", ["install", "v12.22.12"]))
        .then(shell.call("cd", ["subdir"]))
        .then(testNodeVersion(shell, "v12.22.12"))
        .takeSnapshot(shell)
        .execute(shell)
    })

    test(`uses current directory version immediately on env setup`, async () => {
      await writeFile(join(testCwd(), ".node-version"), "v12.22.12")
      await script(shell)
        .then(shell.env({}))
        .then(shell.call("fnm", ["install", "v8.11.3"]))
        .then(shell.call("fnm", ["install", "v12.22.12"]))
        .then(shell.call("fnm", ["use", "v8.11.3"]))
        .then(shell.env({ useOnCd: true }))
        .then(testNodeVersion(shell, "v12.22.12"))
        .execute(shell)
    })

    test(`limits automatic switching to configured project trees`, async () => {
      const project = join(testCwd(), "project one")
      const child = join(project, "child")
      const other = join(testCwd(), "project one-other")
      const second = join(testCwd(), "second")
      await mkdir(child, { recursive: true })
      await mkdir(other, { recursive: true })
      await mkdir(second, { recursive: true })
      await writeFile(join(testCwd(), ".node-version"), "v12.22.12")
      await writeFile(join(project, ".node-version"), "v12.22.12")
      await writeFile(join(child, ".nvmrc"), "v8.11.3")
      await writeFile(join(other, ".node-version"), "v8.11.3")
      await writeFile(join(second, ".node-version"), "v12.22.12")

      await script(shell)
        .then(shell.env({}))
        .then(shell.call("fnm", ["install", "v8.11.3"]))
        .then(shell.call("fnm", ["install", "v12.22.12"]))
        .then(shell.call("fnm", ["default", "v8.11.3"]))
        .then(shell.env({ useOnCd: true }))
        .then(testNodeVersion(shell, "v8.11.3"))
        .then(shell.call("cd", ['"project one"']))
        .then(testNodeVersion(shell, "v12.22.12"))
        .then(shell.env({ useOnCd: true }))
        .then(testNodeVersion(shell, "v12.22.12"))
        .then(shell.call("cd", ["child"]))
        .then(testNodeVersion(shell, "v8.11.3"))
        .then(shell.call("cd", ["../../second"]))
        .then(testNodeVersion(shell, "v12.22.12"))
        .then(shell.call("cd", ['"../project one-other"']))
        .then(testNodeVersion(shell, "v12.22.12"))
        .then(shell.call("fnm", ["use"]))
        .then(testNodeVersion(shell, "v8.11.3"))
        .addExtraEnvVar("FNM_USE_ON_CD_DIRS", [second, project].join(delimiter))
        .execute(shell)
    })

    test(`with resolve-engines`, async () => {
      await mkdir(join(testCwd(), "subdir"), { recursive: true })
      await writeFile(
        join(testCwd(), "subdir", "package.json"),
        JSON.stringify({
          name: "hello",
          engines: {
            node: "v12.22.12",
          },
        }),
      )
      await script(shell)
        .then(shell.env({ useOnCd: true, resolveEngines: true }))
        .then(shell.call("fnm", ["install", "v8.11.3"]))
        .then(shell.call("fnm", ["install", "v12.22.12"]))
        .then(shell.call("cd", ["subdir"]))
        .then(testNodeVersion(shell, "v12.22.12"))
        .execute(shell)
    })

    test(`works after sourcing env twice`, async () => {
      await mkdir(join(testCwd(), "subdir"), { recursive: true })
      await writeFile(join(testCwd(), "subdir", ".node-version"), "v12.22.12")
      await script(shell)
        .then(shell.env({ useOnCd: true }))
        .then(shell.env({ useOnCd: true }))
        .then(shell.call("fnm", ["install", "v8.11.3"]))
        .then(shell.call("fnm", ["install", "v12.22.12"]))
        .then(shell.call("cd", ["subdir"]))
        .then(testNodeVersion(shell, "v12.22.12"))
        .execute(shell)
    })

    test(`doesn't throw on missing env data`, async () => {
      await mkdir(join(testCwd(), "subdir"), { recursive: true })
      await writeFile(
        join(testCwd(), "subdir", "package.json"),
        JSON.stringify({
          name: "hello",
        }),
      )
      await script(shell)
        .then(shell.env({ useOnCd: true, resolveEngines: true }))
        .then(shell.call("cd", ["subdir"]))
        .execute(shell)
    })
  })
}
