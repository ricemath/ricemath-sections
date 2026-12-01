Plan: port 6 shapes to go/hollow_box_ellipse.go and go/straight.go; tests first (replay + property ports).
Why: SECTIONS-GO-4. Keep Rust constants and check order.
- start: `rtk proxy` denied by permissions; reading with Read tool.
- 2026-12-01T17:54:29Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-4c9ac78e3cbe497ca1e7900adf158cbf.md, go/hollow_box_ellipse.go, go/hollow_box_ellipse_test.go, go/straight.go, go/straight_test.go.
- 2026-12-01T18:00:29Z launcher: no commit for 60 s; 540 s elapsed. Files changed so far: docs/worker-notes/demand-4c9ac78e3cbe497ca1e7900adf158cbf.md, go/hollow_box_ellipse.go, go/hollow_box_ellipse_test.go, go/straight.go, go/straight_test.go.
- gate GREEN with compact files. Over the 400-line limit. Largest ratios not captured: go test -v needs approval in this session. Last line.
