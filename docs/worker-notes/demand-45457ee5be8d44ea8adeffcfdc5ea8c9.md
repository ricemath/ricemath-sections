Review finding: gofumpt -l lists go/angle_z_test.go, so the gate fails.
Plan: run gofumpt -d on that file, apply the formatting change only, run the gate.
