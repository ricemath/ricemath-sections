KEY_TAIL: SVERIF-FIX-R4-1-CHANGELOG-BEYOND-01-ITEMS
TITLE: Name the annular sector, rounded tube and filleted I in the CHANGELOG
SIZE: m
DEPENDS_ON: none
TEXT: Finding F9 (D1.16). `CircularSector::annular`, `HollowRectangle::rounded` and `IShape::symmetric_filleted` are public, PLAN.md calls fillets and rounded corners later work, and no CHANGELOG entry names the three. Add them to CHANGELOG.md, in the entry of the release that first had them. Do not change src/ or PLAN.md. Ignored tests it turns on: none.
Files it may change: CHANGELOG.md, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given CHANGELOG.md, when it is searched, then a release entry names `CircularSector::annular`, `HollowRectangle::rounded` and `IShape::symmetric_filleted`.
2. Given the head, when src/ and PLAN.md are compared with the base, then no line is changed.
3. Given docs/sverif/report.md, when it is read, then D1.16 shows yes, F9 is closed and the last line has a new `SVERIF:` grade.
