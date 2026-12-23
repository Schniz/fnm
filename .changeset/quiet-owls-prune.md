---
"fnm": minor
---

add `fnm prune` to uninstall old Node.js versions

`fnm prune` keeps the newest installed version of each major (of each minor with `--minor`, and always of each minor in 0.x), the current version, and any version an alias points to. It asks for confirmation unless you pass `--force`. It works like `nvm prune`.

```sh-session
$ fnm prune --dry-run
Pruning old versions...
Dry run: nothing will be removed.
These versions would be removed:
  v18.20.5
  v20.10.0 (warning: also removes 2 global module(s))
```
