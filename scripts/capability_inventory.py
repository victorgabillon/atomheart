"""Discover owned public declarations without importing optional runtime packages."""

import ast
import hashlib
import json
import re
from pathlib import Path


def python_surface(source: str) -> list[str]:
    """Describe public definitions, members, aliases and explicit export mutations."""
    result: list[str] = []

    def visit(statements: list[ast.stmt], prefix: str = "") -> None:
        for node in statements:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                if node.name.startswith("_") and not (
                    node.name.startswith("__") and node.name.endswith("__")
                ):
                    continue
                if isinstance(node, ast.ClassDef):
                    result.append(
                        prefix
                        + ast.dump(
                            ast.ClassDef(
                                name=node.name,
                                bases=node.bases,
                                keywords=node.keywords,
                                body=[],
                                decorator_list=node.decorator_list,
                                type_params=node.type_params,
                            )
                        )
                    )
                    visit(node.body, prefix + node.name + ".")
                else:
                    node.body = []
                    result.append(prefix + ast.dump(node))
            elif isinstance(node, (ast.Import, ast.ImportFrom)):
                result.append(prefix + ast.dump(node))
            elif isinstance(node, (ast.Assign, ast.AnnAssign, ast.TypeAlias)):
                targets = (
                    node.targets
                    if isinstance(node, ast.Assign)
                    else [node.target if isinstance(node, ast.AnnAssign) else node.name]
                )
                if any(
                    isinstance(target, ast.Name)
                    and (not target.id.startswith("_") or target.id == "__all__")
                    for target in targets
                ):
                    result.append(prefix + ast.dump(node))
            elif (
                isinstance(node, ast.Expr)
                and isinstance(node.value, ast.Call)
                and any(
                    isinstance(item, ast.Name) and item.id == "__all__"
                    for item in ast.walk(node)
                )
            ):
                result.append(prefix + ast.dump(node))
            elif isinstance(node, (ast.If, ast.Try)):
                visit(node.body, prefix)
                visit(node.orelse, prefix)
                if isinstance(node, ast.Try):
                    for handler in node.handlers:
                        visit(handler.body, prefix)
                    visit(node.finalbody, prefix)

    visit(ast.parse(source).body)
    return sorted(result)


def rust_surface(source: str) -> list[str]:
    """Read explicit public Rust headers and complete enum/trait/record contracts.

    The owned crates use ordinary declarations, not generated APIs. Macro exports
    and public impl-trait additions are fenced separately by their declaration.
    This is a conservative source guard, not a Rust type checker.
    """
    source = re.sub(r"/\*.*?\*/|//[^\n]*", "", source, flags=re.DOTALL)
    result = []
    for match in re.finditer(
        r"\bpub\s+(?:(?:const|async|unsafe)\s+)?(?:fn|trait|enum|struct|type|mod|use|const|static)\b",
        source,
    ):
        start = match.start()
        delimiter = (
            r";"
            if re.match(r"pub\s+(use|type|const|static|mod)\b", source[start:])
            else r"[;{]"
        )
        end = re.search(delimiter, source[match.end() :])
        if end is None:
            message = "Unterminated public Rust declaration"
            raise ValueError(message)
        stop = match.end() + end.start() + 1
        if source[stop - 1] == "{" and re.match(
            r"pub\s+(trait|enum|struct)\b", source[start:]
        ):
            depth = 1
            while depth and stop < len(source):
                depth += (source[stop] == "{") - (source[stop] == "}")
                stop += 1
            if depth:
                message = "Unbalanced public Rust declaration"
                raise ValueError(message)
        result.append(" ".join(source[start:stop].split()))
    # These can introduce extension points without a literal `pub` item above.
    result.extend(
        re.findall(
            r"(?m)^\s*(?:impl\s+[^\n{]+\s+for\s+[^\n{]+|#\[macro_export\]|pub\s+macro_rules!\s*\w+)",
            source,
        )
    )
    return sorted(result)


def discover(root: Path) -> dict[str, str]:
    """Fingerprint every owned source module, including empty public surfaces."""
    sources = sorted((root / "src").rglob("*.py")) + sorted(
        (root / "rust/src").rglob("*.rs")
    )
    result = {}
    for path in sources:
        surface = (
            python_surface(path.read_text())
            if path.suffix == ".py"
            else rust_surface(path.read_text())
        )
        encoded = json.dumps(surface, ensure_ascii=True).encode()
        result[path.relative_to(root).as_posix()] = hashlib.sha256(encoded).hexdigest()
    return result


if __name__ == "__main__":
    print(
        json.dumps(
            discover(Path(__file__).resolve().parents[1]), indent=2, sort_keys=True
        )
    )
