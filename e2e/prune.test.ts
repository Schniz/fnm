import { script } from "./shellcode/script.js"
import { Bash, Fish, PowerShell, Zsh } from "./shellcode/shells.js"
import { ScriptLine, Shell } from "./shellcode/shells/types.js"
import { HasRedirectOutput } from "./shellcode/shells/redirect-output.js"
import describe from "./describe.js"
import testCwd from "./shellcode/test-cwd.js"
import testTmpDir from "./shellcode/test-tmp-dir.js"
import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
} from "node:fs"
import { join } from "node:path"

// Permissions can't make an uninstall fail on Windows, nor when running as root.
const canDenyRemoval = process.platform !== "win32" && process.getuid?.() !== 0

for (const shell of [Bash, Zsh, Fish, PowerShell]) {
  describe(shell, () => {
    test(`removes old versions and keeps the newest of each major`, async () => {
      fakeInstall()
      await script(shell)
        // The first installed version becomes the default, so start with the newest.
        .then(shell.call("fnm", ["install", "8.11.3"]))
        .then(shell.call("fnm", ["install", "8.10.0"]))
        .then(shell.call("fnm", ["install", "6.11.3"]))
        .then(saveOutput(shell, shell.call("fnm", ["prune", "--force"])))
        .then(
          shell.hasCommandOutput(
            shell.call("fnm", ["exec", "--using=8", "--", "node", "-v"]),
            "v8.11.3",
            "node version after pruning",
          ),
        )
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toEqual([
        "Pruning old versions...",
        "These versions will be removed:",
        "  v8.10.0",
        "Uninstalled v8.10.0.",
        "Pruned 1 version(s).",
      ])
      expect(installedVersions()).toEqual(["v6.11.3", "v8.11.3"])
    })

    test(`--dry-run lists the versions without removing them`, async () => {
      fakeInstall("v16.2.0", "v16.9.0", "v16.10.0", "v18.0.0")
      await script(shell)
        .then(saveOutput(shell, shell.call("fnm", ["prune", "--dry-run"])))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toEqual([
        "Pruning old versions...",
        "Dry run: nothing will be removed.",
        "These versions would be removed:",
        "  v16.2.0",
        "  v16.9.0",
      ])
      expect(installedVersions()).toEqual([
        "v16.10.0",
        "v16.2.0",
        "v16.9.0",
        "v18.0.0",
      ])
    })

    test(`--minor keeps the newest of each minor`, async () => {
      fakeInstall("v18.19.0", "v18.20.5", "v18.20.7", "v18.21.0")
      await script(shell)
        .then(
          saveOutput(shell, shell.call("fnm", ["prune", "--minor", "--force"])),
        )
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toContain("Pruned 1 version(s).")
      expect(installedVersions()).toEqual(["v18.19.0", "v18.20.7", "v18.21.0"])
    })

    test(`groups 0.x versions by minor without --minor`, async () => {
      fakeInstall("v0.10.48", "v0.10.49", "v0.12.18")
      await script(shell)
        .then(saveOutput(shell, shell.call("fnm", ["prune", "--force"])))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toContain("Pruned 1 version(s).")
      expect(installedVersions()).toEqual(["v0.10.49", "v0.12.18"])
    })

    test(`keeps aliased and default versions`, async () => {
      fakeInstall(
        "v14.0.0",
        "v14.1.0",
        "v16.0.0",
        "v16.1.0",
        "v16.2.0",
        "v18.0.0",
        "v18.1.0",
      )
      await script(shell)
        .then(shell.call("fnm", ["alias", "14.0.0", "lts-fermium"]))
        .then(shell.call("fnm", ["alias", "16.0.0", "work"]))
        .then(shell.call("fnm", ["default", "18.0.0"]))
        .then(saveOutput(shell, shell.call("fnm", ["prune", "--force"])))
        .then(shell.scriptOutputContains(shell.call("fnm", ["ls"]), "work"))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toContain("Pruned 1 version(s).")
      expect(installedVersions()).toEqual([
        "v14.0.0",
        "v14.1.0",
        "v16.0.0",
        "v16.2.0",
        "v18.0.0",
        "v18.1.0",
      ])
    })

    test(`keeps the current version`, async () => {
      fakeInstall("v16.0.0", "v16.1.0", "v16.2.0")
      await script(shell)
        .then(shell.env({}))
        .then(shell.call("fnm", ["use", "16.0.0"]))
        .then(saveOutput(shell, shell.call("fnm", ["prune", "--force"])))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toContain("Pruned 1 version(s).")
      expect(installedVersions()).toEqual(["v16.0.0", "v16.2.0"])
    })

    test(`removes the versions when the confirmation is accepted`, async () => {
      fakeInstall("v16.0.0", "v16.1.0")
      await script(shell)
        .then(saveOutput(shell, `echo y | ${shell.call("fnm", ["prune"])}`))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      const stdout = readOutput("stdout.txt")
      expect(stdout).toContain("These versions will be removed:\n  v16.0.0\n")
      expect(stdout).toContain("Proceed? (y/N)")
      expect(stdout).toContain("Uninstalled v16.0.0.\nPruned 1 version(s).")
      expect(stdout).not.toContain("Aborted.")
      expect(installedVersions()).toEqual(["v16.1.0"])
    })

    test(`aborts when the confirmation is empty`, async () => {
      fakeInstall("v16.0.0", "v16.1.0")
      await script(shell)
        .then(saveOutput(shell, `echo "" | ${shell.call("fnm", ["prune"])}`))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      const stdout = readOutput("stdout.txt")
      expect(stdout).toContain("Proceed? (y/N)")
      expect(stdout).toContain("Aborted.")
      expect(installedVersions()).toEqual(["v16.0.0", "v16.1.0"])
    })

    test(`aborts when stdin is closed`, async () => {
      fakeInstall("v16.0.0", "v16.1.0")
      await script(shell)
        .then(
          saveOutput(
            shell,
            withEmptyStdin(shell, shell.call("fnm", ["prune"])),
          ),
        )
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      const stdout = readOutput("stdout.txt")
      expect(stdout).toContain("Proceed? (y/N)")
      expect(stdout).toContain("Aborted.")
      expect(installedVersions()).toEqual(["v16.0.0", "v16.1.0"])
    })

    test(`reports when there is nothing to prune`, async () => {
      fakeInstall("v16.0.0", "v18.0.0")
      await script(shell)
        .then(saveOutput(shell, shell.call("fnm", ["prune"])))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt")).toEqual([
        "Pruning old versions...",
        "Nothing to prune: every installed version is the newest in its group, the current version, or aliased.",
      ])
      expect(installedVersions()).toEqual(["v16.0.0", "v18.0.0"])
    })

    const testFailedRemoval = canDenyRemoval ? test : test.skip
    testFailedRemoval(
      `reports failed uninstalls and keeps going (Unix, non-root only)`,
      async () => {
        fakeInstall("v16.0.0", "v16.1.0", "v16.2.0")
        const lockedDir = join(versionsDir(), "v16.0.0")
        chmodSync(lockedDir, 0o555)

        try {
          const prune = shell.redirectOutput(
            shell.call("fnm", ["prune", "--force"]),
            { output: "stdout.txt" },
          )
          const exitCode = shell.name() === "Fish" ? "$status" : "$?"
          await script(shell)
            .then(
              `${prune} 2> stderr.txt || echo "exit code: ${exitCode}" >> stdout.txt`,
            )
            .execute(shell)
        } finally {
          chmodSync(lockedDir, 0o755)
        }
        if (!shell.currentlySupported()) return

        expect(readLines("stdout.txt")).toEqual([
          "Pruning old versions...",
          "These versions will be removed:",
          "  v16.0.0",
          "  v16.1.0",
          "Uninstalled v16.1.0.",
          "exit code: 1",
        ])
        const stderr = readLines("stderr.txt")
        expect(stderr).toContain("Failed to uninstall v16.0.0.")
        expect(stderr).toContain("error: Pruned 1 version(s); 1 failed.")
        expect(installedVersions()).toEqual(["v16.0.0", "v16.2.0"])
      },
    )

    test(`warns about global modules`, async () => {
      fakeInstall("v16.0.0", "v16.1.0", "v16.2.0", "v16.3.0")
      fakeGlobalModules("v16.0.0", ["foo", "npm", "corepack", ".bin"])
      fakeGlobalModules("v16.1.0", ["foo", "@scope/a", "@scope/b"])
      fakeGlobalModules("v16.2.0", ["npm", "corepack"])
      await script(shell)
        .then(saveOutput(shell, shell.call("fnm", ["prune", "--dry-run"])))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      expect(readLines("stdout.txt").slice(-3)).toEqual([
        "  v16.0.0 (warning: also removes 1 global module(s))",
        "  v16.1.0 (warning: also removes 3 global module(s))",
        "  v16.2.0",
      ])
    })

    test(`shows the list and the prompt with "quiet" log level`, async () => {
      fakeInstall("v16.0.0", "v16.1.0")
      const prune = shell.call("fnm", ["--log-level", "quiet", "prune"])
      await script(shell)
        .then(saveOutput(shell, `echo y | ${prune}`))
        .takeSnapshot(shell)
        .execute(shell)
      if (!shell.currentlySupported()) return

      const stdout = readOutput("stdout.txt")
      expect(stdout).toContain("These versions will be removed:\n  v16.0.0\n")
      expect(stdout).toContain("Proceed? (y/N)")
      expect(installedVersions()).toEqual(["v16.1.0"])
    })
  })
}

function versionsDir(): string {
  return join(testTmpDir(), "fnm", "node-versions")
}

/** Replaces every installed version with empty installations of `versions` */
function fakeInstall(...versions: string[]): void {
  rmSync(versionsDir(), { recursive: true, force: true })
  for (const version of versions) {
    mkdirSync(join(versionsDir(), version, "installation"), { recursive: true })
  }
}

function fakeGlobalModules(version: string, modules: string[]): void {
  const libDir = process.platform === "win32" ? "" : "lib"
  for (const name of modules) {
    mkdirSync(
      join(
        versionsDir(),
        version,
        "installation",
        libDir,
        "node_modules",
        name,
      ),
      { recursive: true },
    )
  }
}

function installedVersions(): string[] {
  return readdirSync(versionsDir())
    .filter((name) => existsSync(join(versionsDir(), name, "installation")))
    .sort()
}

function readOutput(filename: string): string {
  return readFileSync(join(testCwd(), filename), "utf8").replace(/\r\n/g, "\n")
}

function readLines(filename: string): string[] {
  return readOutput(filename).trimEnd().split("\n")
}

/** Writes the stdout of `command` to `stdout.txt`, and stops the script if it fails */
function saveOutput(
  shell: Pick<Shell, "name"> & HasRedirectOutput,
  command: ScriptLine,
): ScriptLine {
  const line = shell.redirectOutput(command, { output: "stdout.txt" })
  switch (shell.name()) {
    case "Fish":
      return `${line}; or exit 1`
    case "PowerShell":
      return `${line}\nif ($LASTEXITCODE -ne 0) { exit 1 }`
    default:
      // `set -e` stops the script
      return line
  }
}

function withEmptyStdin(
  shell: Pick<Shell, "name">,
  command: ScriptLine,
): ScriptLine {
  return shell.name() === "PowerShell"
    ? `@() | ${command}`
    : `${command} </dev/null`
}
