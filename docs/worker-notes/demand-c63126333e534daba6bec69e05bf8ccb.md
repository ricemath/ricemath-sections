Review the existing C number-form implementation and its generated coverage.
Preserve the current API and fixture values; repair only missing task requirements.
Run focused generation, C/Rust tests and lint checks; the factory runs the full gate.
- 2027-01-01T16:21:11Z launcher: no commit for 68 s; 101 s elapsed. Files changed so far: docs/worker-notes/demand-c63126333e534daba6bec69e05bf8ccb.md.
The shared index exists. Added the generator and a coverage test first; checking its expected initial failure before generating exports.
Generated fourteen scalar ratio/integer exports. Initial coverage failed as intended; fixed generation idempotence. Adding documentation and adapting strict header readers.
Focused tests caught tuple-to-f64 silently rounding integral ratios; added an explicit exact-integer representability check. Adjusted generated integer examples to a common scale.
- 2027-01-01T16:25:57Z launcher: no commit for 64 s; 387 s elapsed. Files changed so far: CHANGELOG.d/number-forms-c.md, capi/README.md, capi/include/ricemath_sections.h, capi/src/lib.rs, capi/src/number_forms.rs, capi/tests/number_forms.rs, capi/tests/number_forms_generated.rs, csharp/tests/Program.cs, docs/c-api.md, docs/c-number-forms.tsv, docs/language-coverage.md, docs/worker-notes/demand-c63126333e534daba6bec69e05bf8ccb.md.
All fourteen generated example/error tests now pass. Fortran, XLL, wasm, Excel and PHP header coverage checks pass; finishing generator lint and remaining language checks.
Workspace tests and clippy are running. Header readers now account for the new exports; the C index and docs describe unsupported allocation-dependent forms.
- 2027-01-01T16:28:30Z launcher: no commit for 60 s; 539 s elapsed. Files changed so far: CHANGELOG.d/number-forms-c.md, ada/tests/ricemath_header_coverage_tests.adb, capi/README.md, capi/include/ricemath_sections.h, capi/src/lib.rs, capi/src/number_forms.rs, capi/tests/number_forms.rs, capi/tests/number_forms_generated.rs, csharp/tests/Program.cs, docs/c-api.md, docs/c-number-forms.tsv, docs/language-coverage.md.
Clippy required one unsafe operation per generated test block and explicit raw output pointers. Updated the generator accordingly and added native f32 index-example calls and every-parameter conversion checks.
The workspace run passed core fixtures and existing C replay tests, then found the documentation checker treating every new form as a separate plain-function example. Adapting that check to retain its plain-function requirement.
Generator and Rust clippy issues are resolved. Recovering generator files from the saved task snapshot after the git-show wrapper returned shortened text; validating syntax before retaining them.
All 75 generated number-form tests, C fixture replay and C documentation example tests pass. Export checking confirms 139 declarations and 139 symbols. Restored complete generator text using shell redirection, then verified Python syntax.
Java and C# coverage, fixture replay, error and thread tests pass. The whole workspace rerun and the Kotlin/Swift coverage builds are running; the full project gate remains reserved for the factory.
Rust formatting, clippy, all Python lint checks, declaration/export matching and existing C smoke checks are green. Added same-as bibliography entries and the generated source to exact-number checking.
