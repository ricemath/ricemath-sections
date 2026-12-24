"""Check a .nupkg: licence, readme, repository, version and the native library.

Uses the standard library only.
"""

import sys
import xml.etree.ElementTree as ET
import zipfile

path, version, rid = sys.argv[1:4]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    nuspec = next(n for n in names if n.endswith(".nuspec"))
    parser = ET.XMLParser()  # noqa: S314, RUF100 - the package is built by this repository, not untrusted
    parser.feed(z.read(nuspec))
    root: ET.Element = parser.close()
    uri = root.tag.split("}")[0].strip("{")
    ns = {"n": uri}
    found = root.find("n:metadata", ns)
    assert found is not None, "no metadata"
    meta: ET.Element = found


def get(tag: str) -> str:
    """Give the text of a metadata element, or an empty string."""
    return meta.findtext("n:" + tag, namespaces=ns) or ""


assert get("id") == "RiceMath.Sections", get("id")
assert get("version") == version, (get("version"), version)
assert get("license") == "MIT OR Apache-2.0", get("license")
assert get("readme") == "README.md"
assert "README.md" in names
assert get("projectUrl").rstrip("/") == "https://ricemath.com", get("projectUrl")
repo = meta.find("n:repository", ns)
assert repo is not None, "repository"
assert repo.get("url", "").startswith("https://github.com/"), "repository"
deps = meta.find("n:dependencies", ns)
assert deps is None or not list(deps.iter("{" + uri + "}dependency")), "package has a dependency"
assert any(n.startswith("runtimes/" + rid + "/native/") for n in names), names
assert any(n.endswith("RiceMath.Sections.xml") for n in names), "no XML documentation"
print("nupkg ok")
