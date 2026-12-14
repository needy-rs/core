@echo off
py -3 -X utf8 "%~dp0python\bootstrap.py" %*
exit /b %errorlevel%
