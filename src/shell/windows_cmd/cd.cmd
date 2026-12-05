@echo off
cd /d %*
if "%FNM_VERSION_FILE_STRATEGY%" == "recursive" (
  fnm use --silent-if-unchanged --on-cd
) else (
  if exist .nvmrc (
    fnm use --silent-if-unchanged --on-cd
  ) else (
    if exist .node-version (
      fnm use --silent-if-unchanged --on-cd
    )
  )
)
@echo on
