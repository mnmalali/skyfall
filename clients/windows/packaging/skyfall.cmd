@echo off
setlocal
title Skyfall
color 0D
"%~dp0bin\freefall-windows.exe" --interactive
exit /b %errorlevel%
