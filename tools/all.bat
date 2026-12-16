@echo off
call "%~dp0release.bat" --bundle --checksums
exit /b %errorlevel%
