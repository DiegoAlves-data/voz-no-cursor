@echo off
chcp 65001 >nul
"%~dp0voz-no-cursor.exe"
if errorlevel 1 pause
