Plan: fix PATH for gnatcheck in tools/gate.sh, verify rules file, make gprbuild AUnit error explicit, repair any gnatcheck findings, log each step here.
05:31 edited ada/gnatcheck.rules to exact form; next gate.sh Ada steps
05:32 gate.sh Ada edits done (PATH, gnatcheck findings, AUnit hard error); running gnatcheck
05:32 gate fixed to -from=gnatcheck.rules (path is relative to gpr dir). planted-goto proof: copy in target/goto-proof
05:32 planted goto: gnatcheck exit=1, goto_probe.adb:5:10 goto statement. Next: full gate run -> target/gate.log
- 2026-12-26T11:34:06Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:35:07Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:36:08Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:37:08Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:38:09Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:39:10Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:40:10Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:41:11Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:42:12Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
05:43 full gate running in bg (target/gate.log), waiting for Ada steps
- 2026-12-26T11:44:13Z launcher: no commit for 60 s; 757 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:45:14Z launcher: no commit for 60 s; 819 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:46:15Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:47:15Z launcher: no commit for 60 s; 940 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:48:16Z launcher: no commit for 60 s; 1001 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:49:17Z launcher: no commit for 60 s; 1061 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:50:18Z launcher: no commit for 60 s; 1122 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:51:19Z launcher: no commit for 60 s; 1183 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:52:19Z launcher: no commit for 60 s; 1244 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:53:20Z launcher: no commit for 60 s; 1304 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:54:21Z launcher: no commit for 60 s; 1365 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:55:21Z launcher: no commit for 60 s; 1426 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:56:22Z launcher: no commit for 60 s; 1486 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:57:23Z launcher: no commit for 60 s; 1548 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
- 2026-12-26T11:58:24Z launcher: no commit for 60 s; 1608 s elapsed. Files changed so far: CHANGELOG.md, ada/gnatcheck.rules, docs/worker-notes/demand-11bd37de149241be869dbca21b0de4bd.md, tools/gate.sh.
05:58 gate GREEN (EXIT=0). Ada steps: gnatcheck ran, AUnit ran. Committing; stopping.
