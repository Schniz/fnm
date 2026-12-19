import { mkdir, readFile, writeFile } from "node:fs/promises"
import { join } from "node:path"
import { script } from "./shellcode/script.js"
import { Bash, Fish, PowerShell, Zsh } from "./shellcode/shells.js"
import testCwd from "./shellcode/test-cwd.js"
import testTmpDir from "./shellcode/test-tmp-dir.js"
import describe from "./describe.js"
import getStderr from "./shellcode/get-stderr.js"

for (const shell of [Bash, Zsh, Fish, PowerShell]) {
  describe(shell, () => {
    test(`"quiet" log level`, async () => {
      await script(shell)
        .then(shell.env({ logLevel: "quiet" }))
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["install", "v8.11.3"]),
            "",
            "fnm install"
          )
        )
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["use", "v8.11.3"]),
            "",
            "fnm use"
          )
        )
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["alias", "v8.11.3", "something"]),
            "",
            "fnm alias"
          )
        )
        .takeSnapshot(shell)
        .execute(shell)
    })

    test("use-on-cd respects the startup log level (#1568)", async () => {
      if (!shell.currentlySupported()) return

      const version = "v12.22.12"
      const versions = join(testTmpDir(), "fnm", "node-versions")
      await mkdir(join(versions, version, "installation"), { recursive: true })
      await writeFile(join(testCwd(), ".node-version"), version)

      const env = shell.call("fnm", [
        "env",
        "--use-on-cd",
        "--shell",
        shell.name().toLowerCase(),
      ])
      await script(shell)
        .then(`${env} --log-level=info 2>info.log`)
        .then(`${env} --log-level=error >error.out 2>error.log`)
        .execute(shell)

      const info = await readFile(join(testCwd(), "info.log"), "utf8")
      expect(info).toContain("Using Node")
      const output = await readFile(join(testCwd(), "error.out"), "utf8")
      expect(output).toContain("FNM_MULTISHELL_PATH")
      expect(output).not.toContain("Using Node")
      expect(await readFile(join(testCwd(), "error.log"), "utf8")).toBe("")
    })

    test("error log level", async () => {
      await script(shell)
        .then(shell.env({ logLevel: "error" }))
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["install", "v8.11.3"]),
            "",
            "fnm install"
          )
        )
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["use", "v8.11.3"]),
            "",
            "fnm use"
          )
        )
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["alias", "v8.11.3", "something"]),
            "",
            "fnm alias"
          )
        )
        .then(
          shell.scriptOutputContains(
            getStderr(shell.call("fnm", ["alias", "abcd", "efg"])),
            `"find requested version"`
          )
        )

        .takeSnapshot(shell)
        .execute(shell)
    })
  })
}
