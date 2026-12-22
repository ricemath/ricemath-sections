"""Validate Maven metadata offline using only the Python standard library."""
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NS = {"m": "http://maven.apache.org/POM/4.0.0"}
pom = ET.parse(ROOT / "java/pom.xml").getroot()


def value(path):
    """Read a required, nonempty POM element."""
    element = pom.find("/".join("m:" + part for part in path.split("/")), NS)
    text = "" if element is None else (element.text or "").strip()
    if not text:
        raise SystemExit(f"POM is missing {path}")
    return text


assert value("modelVersion") == "4.0.0"
assert value("groupId") == "com.ricemath"
assert value("artifactId") == "ricemath-sections"
assert value("version") == tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
assert value("url") == "https://ricemath.com"
for field in ("name", "description", "developers/developer/name", "scm/connection", "scm/developerConnection", "scm/url"):
    value(field)
licenses = pom.findall("m:licenses/m:license", NS)
assert {item.findtext("m:name", namespaces=NS) for item in licenses} == {"MIT License", "Apache License, Version 2.0"}
assert all(item.findtext("m:url", namespaces=NS) for item in licenses)
assert not pom.findall(".//m:dependency", NS), "Java library must have no dependencies"
plugins = {item.text for item in pom.findall("m:build/m:plugins/m:plugin/m:artifactId", NS)}
assert {"maven-source-plugin", "maven-javadoc-plugin"} <= plugins
print("POM: Central metadata, dual licenses, no dependencies and Cargo version match")
