package sections

import (
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"
)

// headerExceptions lists the C names that the Go package does not offer as a function, each with its reason.
// Names are the C names without the prefix rm_sections_ and without the suffix _f32.
var headerExceptions = map[string]string{
	"version":          "the Go package has its own version constant, not a function",
	"error_kind":       "Go returns errors as values (errors.go), not as an error-kind call",
	"error_kind_name":  "Go error values print their own text (errors.go)",
	"status_name":      "Go error values print their own text (errors.go)",
	"principal":        "Go name is PrincipalOf (sections.go)",
	"angle_equal":      "Go name is AngleEqual (angle_z.go)",
	"regular_polygon":  "Go name is RegularPolygon (polygon.go)",
	"torsion_circle":   "Go name is TorsionCircle (torsion.go)",
	"fem_shear_centre": "Go name is FEMShearCentre (fem.go)",
}

// headerGoName gives the Go identifier of a C name without the prefix: snake case to a name in Go's style.
func headerGoName(c string) string {
	var b strings.Builder
	for _, part := range strings.Split(c, "_") {
		if part == "" {
			continue
		}
		b.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return b.String()
}

// TestHeaderFunctionsAreInGo reads the C header and fails when a function of the header is not in the Go package.
// A name in headerExceptions is allowed only with its reason. The test does not read the Go files of the tests.
func TestHeaderFunctionsAreInGo(t *testing.T) {
	header := repoFile(t, "capi/include/ricemath_sections.h")
	re := regexp.MustCompile(`rm_sections_([a-z0-9_]+)\(`)
	names := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(header), -1) {
		n := strings.TrimSuffix(m[1], "_f32")
		names[n] = true
	}

	src := ""
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		src += string(b)
	}

	var keys []string
	for n := range names {
		keys = append(keys, n)
	}
	sort.Strings(keys)
	var missing []string
	for _, n := range keys {
		if _, ok := headerExceptions[n]; ok {
			continue
		}
		g := headerGoName(n)
		if !strings.Contains(src, "func "+g+"[") && !strings.Contains(src, "func "+g+"(") {
			missing = append(missing, n+" ("+g+")")
		}
	}
	if len(missing) > 0 {
		t.Errorf("functions of the C header that the Go package does not have: %s", strings.Join(missing, ", "))
	}
}
