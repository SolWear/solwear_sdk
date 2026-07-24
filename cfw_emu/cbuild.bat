@echo off
call "D:\VSBuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
set SDK=E:\SOLWEAR\solwear_sdk\cfw_emu
set OS=E:\SOLWEAR\solwear_os
set OUT=C:\Users\dedpu\AppData\Local\Temp\claude\e--SOLWEAR\9d64a2e4-c1f4-4217-b7c0-41c8b27a15f9\scratchpad\cbuild
if not exist "%OUT%" mkdir "%OUT%"
cl /nologo /std:c11 /W3 /DCSW_TEST /D_USE_MATH_DEFINES /D_CRT_SECURE_NO_WARNINGS /FIcompat.h ^
 /I "%SDK%\inc" /I "%OS%\main" /I "%OS%\components\st7789" /I "%OS%\components\ui_core" ^
 /I "%OS%\components\hal_buttons" /I "%OS%\components\hal_nfc" /I "%OS%\components\hal_battery" /I "%OS%\components\wallet" ^
 /Fo"%OUT%\\" /Fe"%OUT%\cframe_test.exe" ^
 "%OS%\main\main.c" "%OS%\main\ui_roulette.c" "%OS%\main\os_clock.c" "%OS%\main\os_events.c" ^
 "%OS%\components\ui_core\ui_draw.c" "%OS%\components\ui_core\ui_font.c" ^
 "%SDK%\src\sys_emu.c" "%SDK%\src\st7789_emu.c" "%SDK%\src\hal_emu.c" "%SDK%\src\wallet_emu.c" "%SDK%\src\csw.c"
