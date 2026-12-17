@echo off
setlocal
cd /d "%~dp0.."

cargo build --release || goto :error

set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" (
  echo Inno Setup 6 introuvable.
  goto :error
)

"%ISCC%" /Q "installer\contributions.iss" || goto :error
echo.
echo Installeur pret : dist\Contributions-Setup.exe
pause
exit /b 0

:error
echo.
echo La fabrication de l'installeur a echoue.
pause
exit /b 1
