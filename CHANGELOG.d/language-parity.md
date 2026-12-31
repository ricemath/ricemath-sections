# Language parity check

- New tool tools/check_language_functions.py compares each language folder with the C header, and the header with the exports of the compiled C library. Functions that a language does not have yet are in tools/language_gaps/LANGUAGE.txt (one file for each language, so two languages never conflict); the list only becomes shorter. User page: docs/language-coverage.md.
