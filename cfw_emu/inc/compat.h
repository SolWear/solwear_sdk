// Force-included for the native (MSVC) build of the C firmware. Neutralises
// GCC/ESP-IDF-isms and pulls in POSIX-ish bits MSVC needs.
#pragma once
#ifdef _MSC_VER
#ifndef __attribute__
#define __attribute__(x)
#endif
#define _USE_MATH_DEFINES
#define _CRT_SECURE_NO_WARNINGS
#endif
