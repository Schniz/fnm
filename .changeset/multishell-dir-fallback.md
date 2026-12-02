---
"fnm": patch
---

Fall back when the multishell directory is missing or not writable.

`fnm env` no longer fails when `$XDG_RUNTIME_DIR` does not exist, or when the state directory cannot be written. See https://github.com/Schniz/fnm/issues/1163.
