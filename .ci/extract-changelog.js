#!/usr/bin/env node

/// @ts-check

import fs from "fs"
import path from "path"
import { fileURLToPath } from "url"

const DEFAULT_CHANGELOG_PATH = fileURLToPath(
  new URL("../CHANGELOG.md", import.meta.url),
)

const [rawVersion, changelogPathArgument] = process.argv.slice(2)

if (!rawVersion) {
  console.error("Usage: extract-changelog.js <version> [path/to/CHANGELOG.md]")
  process.exit(1)
}

const version = normalizeVersion(rawVersion)
const changelogPath = changelogPathArgument
  ? path.resolve(changelogPathArgument)
  : DEFAULT_CHANGELOG_PATH

let changelog

try {
  changelog = fs.readFileSync(changelogPath, "utf8")
} catch (error) {
  console.error(
    `Could not read changelog at ${changelogPath}: ${error.message}`,
  )
  process.exit(1)
}

const body = extractSection(changelog, version)

if (body === null) {
  console.error(`No \`## ${version}\` section found in ${changelogPath}`)
  process.exit(1)
}

if (body === "") {
  console.error(`The \`## ${version}\` section in ${changelogPath} is empty`)
  process.exit(1)
}

process.stdout.write(`${body}\n`)

//////////////////////
// Helper functions //
//////////////////////

/**
 * @param {string} version
 * @returns {string}
 */
function normalizeVersion(version) {
  return version.trim().replace(/^v/, "")
}

/**
 * Returns the body of the `## <version>` section without its heading,
 * or null when the section does not exist.
 *
 * Headings in CHANGELOG.md can look like `## 1.39.0`,
 * `## v1.30.1 (2022-01-30)` or `## v1.22.0-beta-1 (2020-10-07)`.
 *
 * @param {string} changelog
 * @param {string} version
 * @returns {string | null}
 */
function extractSection(changelog, version) {
  /** @type {Array<{ heading: string, body: string[] }>} */
  const sections = []
  /** @type {{ heading: string, body: string[] } | null} */
  let currentSection = null

  for (const line of changelog.split(/\r?\n/)) {
    if (/^##\s/.test(line)) {
      currentSection = { heading: line, body: [] }
      sections.push(currentSection)
      continue
    }

    currentSection?.body.push(line)
  }

  const bodies = sections
    .filter((section) => sectionVersion(section.heading) === version)
    .map((section) => section.body.join("\n").trim())

  if (bodies.length === 0) return null

  return bodies.find((body) => body !== "") ?? ""
}

/**
 * @param {string} heading
 * @returns {string}
 */
function sectionVersion(heading) {
  const [version = ""] = heading.replace(/^##\s+/, "").split(/\s+/)
  return normalizeVersion(version)
}
