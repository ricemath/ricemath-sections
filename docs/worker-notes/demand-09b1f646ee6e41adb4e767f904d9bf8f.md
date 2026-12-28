# SECTIONS-PHP-1-PACKAGE-TESTS-AND-PAGE

Will build a PHP 8.2+ FFI package over ricemath-sections-capi: composer.json, generated declarations and wrappers, plain tests (coverage, replay, errors, loader, page), php/gate.sh, and php/README.md. Generator tools/gen_php.py reads the C headers so the function count is not hard-coded. Replay uses the same Java fixture data and tolerances.

Why: php/README.md still says the package is in preparation. The page, tests and loader must match the other language packages and pass check_pages plus php/gate.sh.
