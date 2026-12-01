Plan: fix the review finding (gofumpt -l lists go/sections.go), then run tools/gate.sh and the Go lint steps.
- Cause: no blank lines before the commented/following one-line funcs at the end of go/sections.go.
