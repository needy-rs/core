@echo off
py -3 -X utf8 "%~dp0python\release_windows.py" --bundle %*
exit /b %errorlevel%
