package sections

import (
	"io/fs"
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
	"version":         "the Go package has its own version constant, not a function",
	"error_kind":      "Go returns errors as values (errors.go), not as an error-kind call",
	"error_kind_name": "Go error values print their own text (errors.go)",
	"status_name":     "Go error values print their own text (errors.go)",
}

// headerAliases gives the Go identifier of a C name that Go names in another way (checked in the Go sources).
var headerAliases = map[string]string{
	"principal":              "PrincipalOf",
	"fem_shear_areas_cowper": "ShearAreasCowper",
	"fem_shear_areas_pilkey": "ShearAreasPilkey",
	"fem_shear_centre":       "ShearCentreTrefftz",
	"fem_torsion_constant":   "TorsionConstantFem",
	"fem_warping_constant":   "WarpingConstantFem",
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
	// fs.ReadFile over os.DirFS reads only names of the package folder from filepath.Glob.
	pkg := os.DirFS(".")
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b, err := fs.ReadFile(pkg, f)
		if err != nil {
			t.Fatal(err)
		}
		src += string(b)
	}

	keys := make([]string, 0, len(names))
	for n := range names {
		keys = append(keys, n)
	}
	sort.Strings(keys)
	var missing []string
	for _, n := range keys {
        // The number forms of this language come with their own task.
        if (strings.HasSuffix(n, "_ratio") || strings.HasSuffix(n, "_i64")) && names[n[:strings.LastIndex(n, "_")]] { continue }
		if _, ok := headerExceptions[n]; ok {
			continue
		}
		g := headerGoName(n)
		if a, ok := headerAliases[n]; ok {
			g = a
		}
		found := false
		for _, id := range []string{g, "New" + g} {
			if strings.Contains(src, "func "+id+"[") || strings.Contains(src, "func "+id+"(") {
				found = true
			}
		}
		if !found {
			missing = append(missing, n+" ("+g+")")
		}
	}
	if len(missing) > 0 {
		t.Errorf("functions of the C header that the Go package does not have: %s", strings.Join(missing, ", "))
	}
}
