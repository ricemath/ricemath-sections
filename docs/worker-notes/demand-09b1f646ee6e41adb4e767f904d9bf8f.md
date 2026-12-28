# SECTIONS-PHP-1-PACKAGE-TESTS-AND-PAGE

Will build a PHP 8.2+ FFI package over ricemath-sections-capi: composer.json, generated declarations and wrappers, plain tests (coverage, replay, errors, loader, page), php/gate.sh, and php/README.md. Generator tools/gen_php.py reads the C headers so the function count is not hard-coded. Replay uses the same Java fixture data and tolerances.

Why: php/README.md still says the package is in preparation. The page, tests and loader must match the other language packages and pass check_pages plus php/gate.sh.

Read headers (125 C functions), Java replay (exact bits, 128*eps formed rows, 1e-9 uncertain gradients) and check_pages section rules. Next: generate declarations, wrappers and the page table from the headers.
C library release build finished. Generating fixture replay data and writing gen_php.py plus the PHP sources.
Ruff still reports 37 findings in tools/gen_php.py. Next: wrap long lines, split helpers, then generate PHP sources.
- 2026-12-28T01:28:42Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:29:43Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:30:44Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:31:47Z launcher: no commit for 62 s; 276 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:32:57Z launcher: no commit for 64 s; 346 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:34:11Z launcher: no commit for 64 s; 420 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:35:12Z launcher: no commit for 60 s; 481 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:36:13Z launcher: no commit for 60 s; 542 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:37:15Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:38:17Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:39:19Z launcher: no commit for 60 s; 728 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:40:51Z launcher: no commit for 60 s; 820 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:41:52Z launcher: no commit for 60 s; 881 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:42:53Z launcher: no commit for 60 s; 942 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md.
- 2026-12-28T01:45:16Z launcher: no commit for 77 s; 1085 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md, php/composer.json, php/src/Library.php, php/src/SectionsException.php, php/src/bootstrap.php.
- 2026-12-28T01:46:19Z launcher: no commit for 62 s; 1148 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md, php/composer.json, php/src/Library.php, php/src/SectionsException.php, php/src/bootstrap.php.
- 2026-12-28T01:48:45Z launcher: no commit for 72 s; 1294 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md, php/composer.json, php/src/Library.php, php/src/SectionsException.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T01:49:47Z launcher: no commit for 61 s; 1356 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md, php/composer.json, php/src/Library.php, php/src/SectionsException.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T01:56:44Z launcher: no commit for 60 s; 1773 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md, php/README.md, php/composer.json, php/src/Library.php, php/src/Sections.php, php/src/SectionsException.php, php/src/bootstrap.php, php/src/declarations.h, tools/gen_php.py.
- 2026-12-28T01:57:46Z launcher: no commit for 61 s; 1835 s elapsed. Files changed so far: docs/worker-notes/demand-09b1f646ee6e41adb4e767f904d9bf8f.md, php/README.md, php/composer.json, php/src/Library.php, php/src/Sections.php, php/src/SectionsException.php, php/src/bootstrap.php, php/src/declarations.h, tools/gen_php.py.
