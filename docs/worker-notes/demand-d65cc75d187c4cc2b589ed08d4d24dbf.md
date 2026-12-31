I will inspect the retained lint script and affected gate steps against the packet.
I will preserve existing checks, fix the reported failure, and add focused regression coverage where needed.
I will run the lint-script tests and affected lint commands; the full gate is reserved for the factory.
The retained script already covers the current Excel config; I added the missing Unix test guard and a regression test requiring the strict Excel gate command. The shared lint run is still checking languages.
