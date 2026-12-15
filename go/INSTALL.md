# Install verify for Go

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package is pure Go.

## Install

Run one of these commands in your module:

```sh
go get ricemath.com/verify@latest
go get ricemath.com/verify@v0.1.2
```

Import the package with this line:

```go
import "ricemath.com/verify"
```

## Check the install

Save this program as `main.go` and run `go run .`:

```go
package main

import (
	"fmt"

	"ricemath.com/verify"
)

func main() {
	fmt.Println(verify.NewClass(0.0))
}
```

The output is `+zero`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads that from version 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-verify
cd ricemath-verify/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## Maintainers

The release is the git tag `go/v` plus the version, for example `go/v0.1.2`. If a `go/cgo` package exists, build it with the tag `ricemath_capi`.
