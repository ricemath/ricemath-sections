# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler. The package `ricemath.com/sections` is pure Go.

## Install from the module proxy

Run this command in your module:

```sh
go get ricemath.com/sections@latest
```

To use a fixed version, run `go get ricemath.com/sections@v0.1.1`.

Import the package with this line:

```go
import "ricemath.com/sections"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/sections"
)

func main() {
	s, _ := mustRect().Section()
	fmt.Println(s.Area)
}

func mustRect() sections.Rectangle[float64] { r, _ := sections.NewRectangle(4.0, 6.0); return r }
```

The program prints `24`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The go-import page of ricemath.com names the `go/` folder of the repository, and Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-sections
cd ricemath-sections/go
go test ./...
```

Some tests read files of the repository. These tests run only in a clone.

## For maintainers: the cgo package

The folder `cgo/` holds the optional package `ricemath.com/sections/cgo`.
It needs cgo, a C compiler and the Rust C library.
Build it with the tag `ricemath_capi`: `go test -tags ricemath_capi ./cgo/...`.
See [cgo/doc.go](cgo/doc.go).
