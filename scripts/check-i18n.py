#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Validate Pulse Fluent (.ftl) localization catalogs against i18n/en.

Zero external dependencies (Python standard library only). Supports auditing all
discovered `i18n/*/cosmic_ext_applet_pulse.ftl` catalogs by default, plus
`--require-all` to enforce the full Wave-1 11-locale set and `--root <dir>` for
testing against synthetic fixtures.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass, field
from pathlib import Path
import re
import sys
import unicodedata

DOMAIN_FILENAME = "cosmic_ext_applet_pulse.ftl"
EXPECTED_SPDX = "# SPDX-License-Identifier: GPL-3.0-only"
EXPECTED_COPYRIGHT = "# Copyright (C) 2026 Fernando Ramirez"

WAVE1_LOCALES: frozenset[str] = frozenset(
    {
        "en",
        "de",
        "es",
        "fr",
        "pt-BR",
        "ru",
        "zh-Hans",
        "pl",
        "it",
        "ja",
        "ko",
    }
)
SLAVIC_LOCALES: frozenset[str] = frozenset({"ru", "pl"})
SLAVIC_CLDR_CATEGORIES: frozenset[str] = frozenset({"one", "few", "many", "other"})

# Brand/trademark tokens preserved verbatim whenever present in the English source.
TRADEMARK_TOKENS: tuple[str, ...] = (
    "COSMIC™",
    "COSMIC",
    "Pop!_OS",
    "Flatpak",
    "UDisks2",
    "NVIDIA",
    "AMD",
    "Intel",
    "NVML",
    "System76",
)

PANEL_PILL_PREFIX_KEYS: tuple[str, ...] = (
    "panel-pill-cpu",
    "panel-pill-gpu",
    "panel-pill-memory",
    "panel-pill-sensor",
    "panel-pill-fan",
    "panel-pill-storage",
    "panel-pill-network",
    "panel-pill-battery",
)
PANEL_STR_KEYS: tuple[str, ...] = PANEL_PILL_PREFIX_KEYS + ("panel-gpu-sleeping",)
A11Y_STR_KEYS: tuple[str, ...] = ("panel-a11y-telemetry", "panel-a11y-disabled")
PANEL_STR_MAX_BYTES = 32
A11Y_STR_MAX_BYTES = 64

# Popover geometry budgets (440 px target width, 416 px inner width, 11 px font).
HEADER_TABS_AVAILABLE_PX = 398.0  # 416 - 4 bar padding - 7 * 2 gaps
HEADER_TABS: tuple[tuple[str, int], ...] = (
    ("header-tab-overview", 62),
    ("header-tab-cpu", 32),
    ("header-tab-gpu", 32),
    ("header-tab-fans", 58),
    ("header-tab-storage", 57),
    ("header-tab-memory", 59),
    ("header-tab-net", 36),
    ("header-tab-power", 49),
)
HEADER_TABS_TOTAL_PORTIONS = sum(portion for _, portion in HEADER_TABS)

SETTINGS_TAB_KEYS: tuple[str, ...] = (
    "settings-tab-top-bar",
    "settings-tab-colors",
    "settings-tab-sensors",
    "settings-tab-alerts",
    "settings-tab-general",
)
SETTINGS_TAB_SLOT_PX = 80.8  # (416 - 4 bar padding - 4 * 2 gaps) / 5
TAB_BUTTON_PADDING_PX = 4.0

HEADER_TOOLTIP_KEYS: tuple[str, ...] = (
    "header-pause-tooltip",
    "header-pause-resume-tooltip",
    "header-settings-tooltip",
    "header-settings-tooltip-active",
    "header-close-tooltip",
)
HEADER_TOOLTIP_MAX_PX = 294.0  # 440 - 140 control cluster - 6 gap
HEADER_TOOLTIP_PADDING_PX = 12.0  # tooltip container padding(6) * 2

NARROW_LATIN_CHARS: frozenset[str] = frozenset("ilI.- tfjr")

MESSAGE_HEADER_RE = re.compile(r"^([A-Za-z][A-Za-z0-9_-]*)\s*=\s*(.*)$")
VAR_ONLY_RE = re.compile(r"^\$([A-Za-z][A-Za-z0-9_-]*)$")
STRING_LITERAL_RE = re.compile(r'^"(?:[^"\\]|\\.)*"$')
NUMBER_LITERAL_RE = re.compile(r"^-?\d+(?:\.\d+)?$")
VARIANT_LINE_RE = re.compile(r"^(\*)?\[([A-Za-z0-9_.-]+)\](?:\s+(.*)|\s*)$")
PREFIX_PLACEABLE_RE = re.compile(r"\{\s*\$prefix\s*\}")


@dataclass(frozen=True)
class SelectBlock:
    selector: str
    variant_keys: frozenset[str]
    default_key: str | None


@dataclass(frozen=True)
class FtlEntry:
    key: str
    line_no: int
    value: str


@dataclass
class ParsedCatalog:
    locale: str
    path: Path
    has_spdx: bool = False
    has_copyright: bool = False
    entries: dict[str, FtlEntry] = field(default_factory=dict)
    duplicates: list[tuple[str, int, int]] = field(default_factory=list)
    parse_errors: list[str] = field(default_factory=list)


@dataclass
class LocaleAuditResult:
    locale: str
    key_count: int
    errors: list[str] = field(default_factory=list)

    @property
    def ok(self) -> bool:
        return not self.errors


def estimate_text_width_px(text: str) -> float:
    """Estimate single-line visual glyph width in logical pixels at 11 px font size."""
    width = 0.0
    for ch in text:
        if unicodedata.east_asian_width(ch) in ("W", "F"):
            width += 11.0
        elif ch in NARROW_LATIN_CHARS:
            width += 3.8
        else:
            width += 6.5
    return width


def _update_brace_state(line: str, brace_depth: int, in_string: bool) -> tuple[int, bool, bool]:
    """Update `(brace_depth, in_string)` across a line; return `(depth, in_string, underflow)`."""
    escaped = False
    underflow = False
    for ch in line:
        if in_string:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_string = False
            continue

        if ch == '"' and brace_depth > 0:
            in_string = True
        elif ch == "{":
            brace_depth += 1
        elif ch == "}":
            brace_depth -= 1
            if brace_depth < 0:
                underflow = True
                brace_depth = 0
    return brace_depth, in_string, underflow


def parse_ftl(locale: str, path: Path) -> ParsedCatalog:
    """Parse an FTL file while preserving line numbers and flagging structural errors."""
    catalog = ParsedCatalog(locale=locale, path=path)
    try:
        raw = path.read_text(encoding="utf-8")
    except UnicodeDecodeError as exc:
        catalog.parse_errors.append(f"Invalid UTF-8 encoding: {exc}")
        return catalog

    in_header = True
    cur_key: str | None = None
    cur_line = 0
    cur_lines: list[str] = []
    brace_depth = 0
    in_string = False

    def flush_current() -> None:
        nonlocal cur_key, cur_line, cur_lines
        if cur_key is None:
            return
        value = "\n".join(cur_lines).strip()
        if cur_key in catalog.entries:
            catalog.duplicates.append((cur_key, catalog.entries[cur_key].line_no, cur_line))
        else:
            catalog.entries[cur_key] = FtlEntry(key=cur_key, line_no=cur_line, value=value)
        cur_key = None
        cur_line = 0
        cur_lines = []

    for lineno, line in enumerate(raw.splitlines(), 1):
        stripped = line.strip()

        if in_header:
            if not stripped:
                continue
            if stripped.startswith("#"):
                if stripped == EXPECTED_SPDX:
                    catalog.has_spdx = True
                elif stripped == EXPECTED_COPYRIGHT:
                    catalog.has_copyright = True
                continue
            in_header = False

        if not stripped:
            if cur_key is not None:
                cur_lines.append(line)
            continue

        if stripped.startswith("#") and brace_depth == 0:
            flush_current()
            continue

        if brace_depth > 0:
            # Recover cleanly if a previous select block forgot its closing '}' before the next key.
            if not line[0].isspace() and MESSAGE_HEADER_RE.match(line):
                catalog.parse_errors.append(
                    f"line {cur_line}: key `{cur_key}` has unbalanced '{{' (unclosed before line {lineno})"
                )
                brace_depth = 0
                in_string = False
                flush_current()
            else:
                cur_lines.append(line)
                brace_depth, in_string, underflow = _update_brace_state(
                    line, brace_depth, in_string
                )
                if underflow:
                    catalog.parse_errors.append(
                        f"line {lineno}: unexpected closing '}}' in key `{cur_key}`"
                    )
                continue

        if line[0].isspace():
            if cur_key is None:
                catalog.parse_errors.append(
                    f"line {lineno}: indented continuation line outside any message: {line!r}"
                )
                continue
            cur_lines.append(line)
            brace_depth, in_string, underflow = _update_brace_state(line, brace_depth, in_string)
            if underflow:
                catalog.parse_errors.append(
                    f"line {lineno}: unexpected closing '}}' in key `{cur_key}`"
                )
            continue

        match = MESSAGE_HEADER_RE.match(line)
        if not match:
            catalog.parse_errors.append(f"line {lineno}: invalid top-level FTL syntax: {line!r}")
            continue

        flush_current()
        cur_key = match.group(1)
        cur_line = lineno
        rhs = match.group(2)
        cur_lines = [rhs]
        brace_depth, in_string, underflow = _update_brace_state(rhs, 0, False)
        if underflow:
            catalog.parse_errors.append(
                f"line {lineno}: unexpected closing '}}' in key `{cur_key}`"
            )

    if brace_depth != 0 and cur_key is not None:
        catalog.parse_errors.append(
            f"line {cur_line}: key `{cur_key}` has unbalanced braces (depth {brace_depth} at EOF)"
        )
    flush_current()
    return catalog


def _extract_top_level_braces(text: str) -> tuple[list[str], list[str]]:
    """Extract top-level `{ ... }` contents from `text` and report brace balance errors."""
    blocks: list[str] = []
    errors: list[str] = []
    depth = 0
    in_string = False
    escaped = False
    start_idx = -1

    for idx, ch in enumerate(text):
        if in_string:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_string = False
            continue

        if ch == '"' and depth > 0:
            in_string = True
        elif ch == "{":
            if depth == 0:
                start_idx = idx + 1
            depth += 1
        elif ch == "}":
            if depth == 0:
                errors.append("unmatched closing '}'")
            else:
                depth -= 1
                if depth == 0:
                    blocks.append(text[start_idx:idx])
                    start_idx = -1

    if depth != 0:
        errors.append(f"unclosed '{{' (remaining brace depth {depth})")
    if in_string:
        errors.append("unterminated string literal inside placeable")

    return blocks, errors


def _find_top_level_arrow(expr: str) -> int:
    """Return index of `->` at brace depth 0 outside strings, or -1 if absent."""
    depth = 0
    in_string = False
    escaped = False
    i = 0
    n = len(expr)
    while i < n:
        ch = expr[i]
        if in_string:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_string = False
            i += 1
            continue

        if ch == '"':
            in_string = True
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth = max(0, depth - 1)
        elif depth == 0 and ch == "-" and i + 1 < n and expr[i + 1] == ">":
            return i
        i += 1
    return -1


def analyze_message_value(
    key: str,
    value: str,
) -> tuple[set[str], list[SelectBlock], list[str]]:
    """Validate placeables and select/plural blocks in a message value.

    Returns `(referenced_variables, select_blocks, errors)`.
    """
    variables: set[str] = set()
    select_blocks: list[SelectBlock] = []
    errors: list[str] = []

    top_blocks, brace_errs = _extract_top_level_braces(value)
    for err in brace_errs:
        errors.append(f"key `{key}`: {err}")

    for raw_expr in top_blocks:
        arrow_idx = _find_top_level_arrow(raw_expr)
        if arrow_idx == -1:
            expr = raw_expr.strip()
            var_match = VAR_ONLY_RE.match(expr)
            if var_match:
                variables.add(var_match.group(1))
            elif STRING_LITERAL_RE.match(expr) or NUMBER_LITERAL_RE.match(expr):
                continue
            else:
                errors.append(f"key `{key}`: invalid Fluent placeable `{{{raw_expr}}}`")
            continue

        selector_raw = raw_expr[:arrow_idx].strip()
        sel_match = VAR_ONLY_RE.match(selector_raw)
        if not sel_match:
            errors.append(
                f"key `{key}`: invalid select expression selector `{selector_raw}` (expected `$var`)"
            )
            selector_name = selector_raw
        else:
            selector_name = sel_match.group(1)
            variables.add(selector_name)

        variants_raw = raw_expr[arrow_idx + 2 :]
        parsed_variants: list[tuple[bool, str, list[str]]] = []

        for raw_line in variants_raw.splitlines():
            s = raw_line.strip()
            if not s:
                continue

            if s.startswith("[") or s.startswith("*"):
                v_match = VARIANT_LINE_RE.match(s)
                if not v_match:
                    errors.append(f"key `{key}`: invalid select variant marker `{s}`")
                    continue
                is_default = bool(v_match.group(1))
                variant_key = v_match.group(2)
                first_body = v_match.group(3) or ""
                parsed_variants.append((is_default, variant_key, [first_body]))
            else:
                if not parsed_variants:
                    errors.append(
                        f"key `{key}`: unexpected text before first select variant: `{s}`"
                    )
                    continue
                parsed_variants[-1][2].append(raw_line)

        if not parsed_variants:
            errors.append(f"key `{key}`: select block on `${selector_name}` has no variants")
            continue

        seen_variant_keys: set[str] = set()
        default_keys: list[str] = []
        for is_default, variant_key, body_lines in parsed_variants:
            if variant_key in seen_variant_keys:
                errors.append(
                    f"key `{key}`: duplicate select variant `[{variant_key}]` on `${selector_name}`"
                )
            seen_variant_keys.add(variant_key)
            if is_default:
                default_keys.append(variant_key)

            variant_body = "\n".join(body_lines).strip()
            if not variant_body:
                errors.append(
                    f"key `{key}`: empty body in select variant `[{variant_key}]` on `${selector_name}`"
                )
                continue

            nested_vars, nested_selects, nested_errs = analyze_message_value(key, variant_body)
            variables.update(nested_vars)
            select_blocks.extend(nested_selects)
            errors.extend(nested_errs)

        if len(default_keys) != 1:
            errors.append(
                f"key `{key}`: select block on `${selector_name}` must have exactly 1 `*` default variant, found {len(default_keys)}"
            )

        select_blocks.append(
            SelectBlock(
                selector=selector_name,
                variant_keys=frozenset(seen_variant_keys),
                default_key=default_keys[0] if len(default_keys) == 1 else None,
            )
        )

    return variables, select_blocks, errors


def audit_locale(
    catalog: ParsedCatalog,
    en_catalog: ParsedCatalog,
    en_vars: dict[str, set[str]],
    en_selects: dict[str, list[SelectBlock]],
) -> LocaleAuditResult:
    """Run all i18n checks on a single parsed locale catalog against `en`."""
    result = LocaleAuditResult(locale=catalog.locale, key_count=len(catalog.entries))

    # 1. SPDX & Copyright header
    if not catalog.has_spdx:
        result.errors.append(f"missing required header `{EXPECTED_SPDX}`")
    if not catalog.has_copyright:
        result.errors.append(f"missing required header `{EXPECTED_COPYRIGHT}`")

    # Parser-level syntax & duplicate checks
    for err in catalog.parse_errors:
        result.errors.append(f"syntax: {err}")
    for dup_key, first_line, dup_line in catalog.duplicates:
        result.errors.append(
            f"duplicate key `{dup_key}` (first at line {first_line}, duplicate at line {dup_line})"
        )

    # 2. 100% key parity with `en`
    en_keys = set(en_catalog.entries.keys())
    loc_keys = set(catalog.entries.keys())
    missing = sorted(en_keys - loc_keys)
    extra = sorted(loc_keys - en_keys)
    if missing:
        preview = ", ".join(missing[:10])
        suffix = f" (+{len(missing) - 10} more)" if len(missing) > 10 else ""
        result.errors.append(f"{len(missing)} missing key(s): {preview}{suffix}")
    if extra:
        preview = ", ".join(extra[:10])
        suffix = f" (+{len(extra) - 10} more)" if len(extra) > 10 else ""
        result.errors.append(f"{len(extra)} extra key(s): {preview}{suffix}")

    # Per-key checks: non-empty, variables, select/plural syntax, Slavic 4-form, trademarks
    for key, entry in sorted(catalog.entries.items()):
        if not entry.value:
            result.errors.append(f"line {entry.line_no}: empty value for key `{key}`")
            continue

        loc_vars, loc_selects, expr_errs = analyze_message_value(key, entry.value)
        for err in expr_errs:
            result.errors.append(f"line {entry.line_no}: {err}")

        if key in en_vars:
            expected_vars = en_vars[key]
            if loc_vars != expected_vars:
                missing_v = sorted(expected_vars - loc_vars)
                extra_v = sorted(loc_vars - expected_vars)
                details: list[str] = []
                if missing_v:
                    details.append("missing " + ", ".join(f"${v}" for v in missing_v))
                if extra_v:
                    details.append("extra " + ", ".join(f"${v}" for v in extra_v))
                result.errors.append(
                    f"line {entry.line_no}: variable mismatch in `{key}` ({'; '.join(details)})"
                )

        if catalog.locale in SLAVIC_LOCALES and key in en_selects and en_selects[key]:
            expected_count = len(en_selects[key])
            if len(loc_selects) != expected_count:
                result.errors.append(
                    f"line {entry.line_no}: Slavic locale `{catalog.locale}` key `{key}` expected "
                    f"{expected_count} plural select block(s), found {len(loc_selects)}"
                )
            for sb in loc_selects:
                missing_cats = sorted(SLAVIC_CLDR_CATEGORIES - sb.variant_keys)
                if missing_cats:
                    result.errors.append(
                        f"line {entry.line_no}: Slavic locale `{catalog.locale}` key `{key}` "
                        f"select on `${sb.selector}` missing CLDR category(s): {', '.join(missing_cats)}"
                    )
                if sb.default_key != "other":
                    result.errors.append(
                        f"line {entry.line_no}: Slavic locale `{catalog.locale}` key `{key}` "
                        f"select on `${sb.selector}` must mark `*[other]` as default (found `*{sb.default_key}`)"
                    )

        # Trademark preservation
        if key in en_catalog.entries:
            en_val = en_catalog.entries[key].value
            for token in TRADEMARK_TOKENS:
                if token in en_val and token not in entry.value:
                    result.errors.append(
                        f"line {entry.line_no}: trademark/brand token `{token}` missing from `{key}`"
                    )

    # 5. Exact `app-name = Pulse`
    if "app-name" in catalog.entries and catalog.entries["app-name"].value != "Pulse":
        result.errors.append(
            f"`app-name` must equal `Pulse`, found {catalog.entries['app-name'].value!r}"
        )

    # 6. `PanelStr` (`FixedStr<32>` <= 32 UTF-8 bytes)
    for key in PANEL_STR_KEYS:
        if key in catalog.entries:
            val = catalog.entries[key].value
            byte_len = len(val.encode("utf-8"))
            if byte_len > PANEL_STR_MAX_BYTES:
                result.errors.append(
                    f"PanelStr overflow: `{key}` = {val!r} is {byte_len} UTF-8 bytes (max {PANEL_STR_MAX_BYTES})"
                )

    # 7. `A11yStr` (`FixedStr<64>` <= 64 UTF-8 bytes) across every panel-pill-* prefix
    prefixes = [
        (pk, catalog.entries[pk].value)
        for pk in PANEL_PILL_PREFIX_KEYS
        if pk in catalog.entries
    ]
    for a11y_key in A11Y_STR_KEYS:
        if a11y_key not in catalog.entries:
            continue
        template = catalog.entries[a11y_key].value
        for prefix_key, prefix_val in prefixes:
            rendered = PREFIX_PLACEABLE_RE.sub(lambda _: prefix_val, template)
            byte_len = len(rendered.encode("utf-8"))
            if byte_len > A11Y_STR_MAX_BYTES:
                result.errors.append(
                    f"A11yStr overflow: `{a11y_key}` with `{prefix_key}` ({prefix_val!r}) -> "
                    f"{rendered!r} is {byte_len} UTF-8 bytes (max {A11Y_STR_MAX_BYTES})"
                )

    # 8. UI visual-width budgets
    for tab_key, portion in HEADER_TABS:
        if tab_key not in catalog.entries:
            continue
        label = catalog.entries[tab_key].value
        slot_px = HEADER_TABS_AVAILABLE_PX * (portion / HEADER_TABS_TOTAL_PORTIONS)
        required_px = estimate_text_width_px(label) + TAB_BUTTON_PADDING_PX
        if required_px > slot_px:
            result.errors.append(
                f"header tab width overflow: `{tab_key}` = {label!r} needs {required_px:.1f} px > slot {slot_px:.1f} px"
            )

    for tab_key in SETTINGS_TAB_KEYS:
        if tab_key not in catalog.entries:
            continue
        label = catalog.entries[tab_key].value
        required_px = estimate_text_width_px(label) + TAB_BUTTON_PADDING_PX
        if required_px > SETTINGS_TAB_SLOT_PX:
            result.errors.append(
                f"settings tab width overflow: `{tab_key}` = {label!r} needs {required_px:.1f} px > slot {SETTINGS_TAB_SLOT_PX:.1f} px"
            )

    for tip_key in HEADER_TOOLTIP_KEYS:
        if tip_key not in catalog.entries:
            continue
        tip = catalog.entries[tip_key].value
        required_px = estimate_text_width_px(tip) + HEADER_TOOLTIP_PADDING_PX
        if required_px > HEADER_TOOLTIP_MAX_PX:
            result.errors.append(
                f"header tooltip width overflow: `{tip_key}` = {tip!r} needs {required_px:.1f} px > max {HEADER_TOOLTIP_MAX_PX:.1f} px"
            )

    return result


def discover_locale_files(i18n_dir: Path) -> list[tuple[str, Path]]:
    """Return sorted `(locale, path)` pairs for `i18n/*/cosmic_ext_applet_pulse.ftl`."""
    if not i18n_dir.is_dir():
        return []
    found: list[tuple[str, Path]] = []
    for child in sorted(i18n_dir.iterdir()):
        if not child.is_dir():
            continue
        ftl = child / DOMAIN_FILENAME
        if ftl.is_file():
            found.append((child.name, ftl))
    # Place canonical `en` first for clear summary ordering.
    found.sort(key=lambda item: (0 if item[0] == "en" else 1, item[0]))
    return found


def run_audit(root: Path, require_all: bool) -> int:
    i18n_dir = root / "i18n"
    discovered = discover_locale_files(i18n_dir)
    discovered_map = dict(discovered)

    global_errors: list[str] = []
    if "en" not in discovered_map:
        print(
            f"ERROR: canonical English catalog not found at {i18n_dir / 'en' / DOMAIN_FILENAME}",
            file=sys.stderr,
        )
        return 1

    if require_all:
        found_set = frozenset(discovered_map.keys())
        missing_locales = sorted(WAVE1_LOCALES - found_set)
        unexpected_locales = sorted(found_set - WAVE1_LOCALES)
        if missing_locales:
            global_errors.append(
                f"--require-all: missing locale(s): {', '.join(missing_locales)}"
            )
        if unexpected_locales:
            global_errors.append(
                f"--require-all: unexpected locale(s) outside Wave-1 set: {', '.join(unexpected_locales)}"
            )

    en_catalog = parse_ftl("en", discovered_map["en"])
    en_vars: dict[str, set[str]] = {}
    en_selects: dict[str, list[SelectBlock]] = {}
    for key, entry in en_catalog.entries.items():
        vset, sblocks, _ = analyze_message_value(key, entry.value)
        en_vars[key] = vset
        en_selects[key] = sblocks

    results: list[LocaleAuditResult] = []
    for locale, ftl_path in discovered:
        catalog = en_catalog if locale == "en" else parse_ftl(locale, ftl_path)
        results.append(audit_locale(catalog, en_catalog, en_vars, en_selects))

    total_keys = sum(res.key_count for res in results)
    failed_locales = [res for res in results if not res.ok]

    # Print clean summary table
    print(f"Pulse i18n Audit ({i18n_dir})")
    print("-" * 60)
    print(f"{'Locale':<12} {'Keys':>8} {'Issues':>8} {'Status':<10}")
    print("-" * 60)
    for res in results:
        status = "PASS" if res.ok else "FAIL"
        print(f"{res.locale:<12} {res.key_count:>8} {len(res.errors):>8} {status:<10}")
    print("-" * 60)
    print(
        f"Locales checked: {len(results)} | Total keys validated: {total_keys} | "
        f"Reference (en): {len(en_catalog.entries)} keys"
    )

    if global_errors:
        print("\nGlobal check failures:", file=sys.stderr)
        for err in global_errors:
            print(f"  - {err}", file=sys.stderr)

    if failed_locales:
        print("\nPer-locale failures:", file=sys.stderr)
        for res in failed_locales:
            print(f"  [{res.locale}] ({len(res.errors)} issue(s)):", file=sys.stderr)
            for err in res.errors:
                print(f"    - {err}", file=sys.stderr)

    return 1 if (global_errors or failed_locales) else 0


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    default_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(
        description="Audit Pulse Fluent (.ftl) catalogs for key/var parity, plural syntax, byte limits, and UI width budgets."
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=default_root,
        help="Repository root containing i18n/ (default: repository root)",
    )
    parser.add_argument(
        "--require-all",
        action="store_true",
        help="Assert all 11 Wave-1 locales (en + 10 translations) are present",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    return run_audit(args.root.resolve(), require_all=args.require_all)


if __name__ == "__main__":
    raise SystemExit(main())
