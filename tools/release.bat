@echo off
py -3 -X utf8 "%~dp0python\packaging\release_windows.py" %*
exit /b %errorlevel%
