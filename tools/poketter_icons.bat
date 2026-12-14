@echo off
py -3 -X utf8 "%~dp0python\bootstrap.py" --poketter-icons
exit /b %errorlevel%
