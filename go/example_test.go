package verify_test

import (
	"errors"
	"fmt"
	"math"

	verify "github.com/ricemath/ricemath-verify-rust/go"
)

// The examples use the first successful exact.tsv row for each function.
func ExampleNewClass() {
	// docs:start
	x := 0.0
	fmt.Printf("class(%.10g) = %s\n", x, verify.NewClass(x))
	// docs:end

	// Output:
	// class(0) = +zero
}

func ExampleUlpDistance() {
	distance, ok := verify.UlpDistance(0.0, 0.0)
	fmt.Printf("distance = %d, defined = %t\n", distance, ok)
	// Output:
	// distance = 0, defined = true
}

func ExampleNewXBin() {
	bin, err := verify.NewXBin(verify.NewLinearAxis(0, 1), 1, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("bin = %d, inside = %t\n", bin.Index, bin.Kind == verify.XBinBin)
	// Output:
	// bin = 0, inside = true
}

func ExampleParseTable() {
	text := "# generator: x\n# columns: a b\nfunction\ttype\targs\nulp_size\tf64\t0x1\nulp_size\tf32\t0x2\n"
	table, err := verify.ParseTable[float64](text)
	if err != nil {
		panic(err)
	}
	fmt.Printf("columns = %d, headers = %d, records = %d\n", table.ColumnCount(), table.HeaderLines(), table.RecordCount())
	// Output:
	// columns = 3, headers = 2, records = 2
}

// The first error row is ulp_size(+Inf), InvalidInput:x.
func Example_errors() {
	// docs:start
	_, err := verify.UlpSize(math.Inf(1))
	fmt.Printf("invalid input = %t\n", errors.Is(err, verify.ErrInvalidInput))
	var invalid *verify.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument = %s, reason = %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end

	// Output:
	// invalid input = true
	// argument = x, reason = must be finite
	// invalid input x: must be finite
}
