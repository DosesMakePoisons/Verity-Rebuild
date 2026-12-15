@echo off
set PYTHONUTF8=1
python -I -B "%~dp0guard.py"
if not errorlevel 1 exit /b 0
if errorlevel 3 goto unavailable
if errorlevel 2 exit /b 2
:unavailable
echo Verity guard unavailable. Restore Python and the project hook. 1>&2
exit /b 2
