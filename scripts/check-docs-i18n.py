#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 Fernando Ramirez
"""Validate Pulse Markdown documentation across canonical English and docs/i18n/<locale>/.

Zero external dependencies (Python standard library only). Validates:
- All 6 canonical English documents (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`,
  `CHANGELOG.md`, `docs/PERFORMANCE.md`, `docs/PUBLISHING.md`): UTF-8 integrity,
  complete 11-language switcher with bold `English` and exact links to all 10 locales,
  valid local relative links/images/anchors, and SPDX/trademark invariants.
- Presence of all 6 canonical documents per locale under docs/i18n/<locale>/.
- Complete 11-language switcher bar with exact relative paths at the top of each doc.
- Valid local relative Markdown & HTML links, image targets, and intra-doc anchors
  (excusing pending Wave B locale doc targets unless --require-all is set).
- Verbatim preservation of brand/trademark terms from canonical English docs and
  absence of forbidden regressions (`COSMIC Pulse`, `cosmic-applet-pulse`).
- 1:1 structural parity (heading levels, section completeness, fenced code blocks,
  image tags, UTF-8 integrity, zero placeholder markers).
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass, field
import html
from pathlib import Path
import re
import sys
import unicodedata

CANONICAL_DOCS: dict[str, str] = {
    "README.md": "README.md",
    "CONTRIBUTING.md": "CONTRIBUTING.md",
    "SECURITY.md": "SECURITY.md",
    "CHANGELOG.md": "CHANGELOG.md",
    "PERFORMANCE.md": "docs/PERFORMANCE.md",
    "PUBLISHING.md": "docs/PUBLISHING.md",
}

ROOT_CANONICAL_DOCS: frozenset[str] = frozenset(
    {"README.md", "CONTRIBUTING.md", "SECURITY.md", "CHANGELOG.md"}
)
DOCS_SUBDIR_CANONICAL_DOCS: frozenset[str] = frozenset(
    {"PERFORMANCE.md", "PUBLISHING.md"}
)

WAVE_A_LOCALES: tuple[str, ...] = ("de", "es", "fr", "it", "pt-BR")
WAVE_B_LOCALES: tuple[str, ...] = ("ja", "ko", "pl", "ru", "zh-Hans")
WAVE_B_LOCALE_SET: frozenset[str] = frozenset(WAVE_B_LOCALES)

ALL_TARGET_LOCALES: tuple[str, ...] = (
    "de",
    "es",
    "fr",
    "it",
    "ja",
    "ko",
    "pl",
    "pt-BR",
    "ru",
    "zh-Hans",
)
ALL_TARGET_LOCALE_SET: frozenset[str] = frozenset(ALL_TARGET_LOCALES)
ALL_LOCALES: tuple[str, ...] = ("en",) + ALL_TARGET_LOCALES
ALL_LOCALE_SET: frozenset[str] = frozenset(ALL_LOCALES)

LOCALE_NATIVE_NAMES: dict[str, str] = {
    "en": "English",
    "de": "Deutsch",
    "es": "Español",
    "fr": "Français",
    "it": "Italiano",
    "ja": "日本語",
    "ko": "한국어",
    "pl": "Polski",
    "pt-BR": "Português (Brasil)",
    "ru": "Русский",
    "zh-Hans": "简体中文",
}

# Verbatim brand, trademark, crate, and identifier tokens preserved whenever
# present in the corresponding canonical English document.
BRAND_TOKENS: tuple[str, ...] = (
    "Pulse",
    "COSMIC™",
    "Pop!_OS",
    "Flatpak",
    "UDisks2",
    "NVIDIA",
    "AMD",
    "Intel",
    "NVML",
    "System76",
    "libcosmic",
    "cosmic-config",
    "cosmic-ext-applet-pulse",
    "io.github.fernandox7.CosmicExtAppletPulse",
)

# Tokens that must appear across every complete 6-doc locale suite.
SUITE_REQUIRED_TOKENS: tuple[str, ...] = ("Pulse", "COSMIC™", "System76")

FENCE_RE = re.compile(r"^\s*(`{3,}|~{3,})(.*)$")
HEADING_RE = re.compile(r"^(#{1,6})\s+(.+?)\s*#*\s*$")
INLINE_CODE_RE = re.compile(r"(`+)([^`]|(?<!`)(?:`(?!`)))*?\1")
HTML_ATTR_LINK_RE = re.compile(
    r"""(?:href|src)\s*=\s*(?:"([^"]+)"|'([^']+)')""", re.IGNORECASE
)
HTML_ID_RE = re.compile(
    r"""\b(?:id|name)\s*=\s*(?:"([^"]+)"|'([^']+)')""", re.IGNORECASE
)
HTML_IMG_RE = re.compile(r"<img\b", re.IGNORECASE)
FORBIDDEN_COSMIC_PULSE_RE = re.compile(r"\bCOSMIC\s+Pulse\b", re.IGNORECASE)
FORBIDDEN_COSMIC_APPLET_RE = re.compile(r"\bcosmic-applet-pulse\b", re.IGNORECASE)
# Case-sensitive on purpose: lowercase "todo"/"toda" are ordinary words in es/pt-BR.
PLACEHOLDER_RE = re.compile(r"\b(?:TODO|TBD|FIXME|XXX)\b|\[TRANSLATE\b")

EXPECTED_PERFORMANCE_SPDX = (
    "<!-- SPDX-License-Identifier: GPL-3.0-only -->",
    "<!-- Copyright (C) 2026 Fernando Ramirez -->",
)


@dataclass(frozen=True)
class Heading:
    level: int
    line: int
    text: str
    slug: str
    has_body: bool


@dataclass(frozen=True)
class LinkRef:
    line: int
    target: str
    kind: str  # "markdown" or "html"


@dataclass
class DocAnalysis:
    path: Path
    text: str
    headings: list[Heading]
    slugs: set[str]
    fence_langs: list[str]
    unclosed_fence_line: int | None
    links: list[LinkRef]
    img_tag_count: int
    non_fence_lines: list[tuple[int, str]]
    non_whitespace_chars: int


@dataclass
class ValidationReport:
    errors: list[str] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)
    checked_files: int = 0
    checked_links: int = 0
    pending_wave_b_links: int = 0


def github_heading_slug(heading_text: str) -> str:
    """Compute GitHub-compatible Markdown heading anchor slug (Unicode-aware)."""
    cleaned = re.sub(r"<[^>]+>", "", heading_text)
    cleaned = html.unescape(cleaned)
    cleaned = re.sub(r"!\[([^\]]*)\]\([^)]*\)", r"\1", cleaned)
    cleaned = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", cleaned)
    cleaned = cleaned.replace("`", "")
    cleaned = cleaned.strip().lower()
    out: list[str] = []
    for ch in cleaned:
        if ch == " ":
            out.append("-")
        elif ch in ("-", "_"):
            out.append(ch)
        else:
            cat = unicodedata.category(ch)
            if cat and cat[0] in ("L", "M", "N"):
                out.append(ch)
    return "".join(out)


def strip_inline_code(line: str) -> str:
    """Replace inline Markdown backtick spans with spaces to avoid false matches."""
    out: list[str] = []
    i = 0
    n = len(line)
    while i < n:
        if line[i] == "`":
            j = i
            while j < n and line[j] == "`":
                j += 1
            ticks = line[i:j]
            end = line.find(ticks, j)
            if end != -1:
                out.append(" " * (end + len(ticks) - i))
                i = end + len(ticks)
                continue
        out.append(line[i])
        i += 1
    return "".join(out)


def extract_markdown_links_from_line(line: str, line_no: int) -> list[LinkRef]:
    """Extract Markdown links/images from a single non-fenced line, incl. nested badges."""
    clean = strip_inline_code(line)
    refs: list[LinkRef] = []
    i = 0
    n = len(clean)
    while i < n:
        if clean[i] == "[":
            depth = 1
            j = i + 1
            while j < n and depth > 0:
                if clean[j] == "\\":
                    j += 2
                    continue
                if clean[j] == "[":
                    depth += 1
                elif clean[j] == "]":
                    depth -= 1
                j += 1
            if depth == 0 and j < n and clean[j] == "(":
                k = j + 1
                pdepth = 1
                while k < n and pdepth > 0:
                    if clean[k] == "\\":
                        k += 2
                        continue
                    if clean[k] == "(":
                        pdepth += 1
                    elif clean[k] == ")":
                        pdepth -= 1
                    k += 1
                if pdepth == 0:
                    raw_dest = clean[j + 1 : k - 1].strip()
                    if raw_dest:
                        if raw_dest.startswith("<"):
                            end_angle = raw_dest.find(">")
                            dest = (
                                raw_dest[1:end_angle].strip()
                                if end_angle != -1
                                else raw_dest
                            )
                        else:
                            dest = raw_dest.split()[0]
                        if dest:
                            refs.append(LinkRef(line=line_no, target=dest, kind="markdown"))
        i += 1
    return refs


def analyze_document(path: Path, text: str) -> DocAnalysis:
    """Parse headings, fenced code blocks, links, anchors, and structure of a Markdown doc."""
    lines = text.splitlines()
    in_fence = False
    fence_char = ""
    fence_len = 0
    fence_open_line: int | None = None
    fence_langs: list[str] = []
    non_fence_lines: list[tuple[int, str]] = []
    raw_headings: list[tuple[int, int, str]] = []
    links: list[LinkRef] = []
    slug_counts: dict[str, int] = {}
    slugs: set[str] = set()
    img_tag_count = 0

    for line_no, line in enumerate(lines, start=1):
        m_fence = FENCE_RE.match(line)
        if m_fence:
            marker = m_fence.group(1)
            info = m_fence.group(2).strip()
            if not in_fence:
                in_fence = True
                fence_char = marker[0]
                fence_len = len(marker)
                fence_open_line = line_no
                lang = info.split()[0].lower() if info else ""
                fence_langs.append(lang)
                continue
            if marker[0] == fence_char and len(marker) >= fence_len and not info:
                in_fence = False
                fence_open_line = None
                continue

        if in_fence:
            continue

        non_fence_lines.append((line_no, line))
        clean_line = strip_inline_code(line)

        m_head = HEADING_RE.match(line)
        if m_head:
            level = len(m_head.group(1))
            heading_text = m_head.group(2).strip()
            raw_headings.append((level, line_no, heading_text))

        for m_id in HTML_ID_RE.finditer(clean_line):
            anchor = (m_id.group(1) or m_id.group(2) or "").strip()
            if anchor:
                slugs.add(anchor)

        for m_html in HTML_ATTR_LINK_RE.finditer(clean_line):
            target = (m_html.group(1) or m_html.group(2) or "").strip()
            if target:
                links.append(LinkRef(line=line_no, target=target, kind="html"))

        img_tag_count += len(HTML_IMG_RE.findall(clean_line))
        links.extend(extract_markdown_links_from_line(line, line_no))

    headings: list[Heading] = []
    for idx, (level, line_no, heading_text) in enumerate(raw_headings):
        next_line = (
            raw_headings[idx + 1][1]
            if idx + 1 < len(raw_headings)
            else len(lines) + 1
        )
        section_slice = lines[line_no : next_line - 1]
        has_body = any(
            s.strip() and not re.fullmatch(r"[-*_]{3,}", s.strip())
            for s in section_slice
        )
        base = github_heading_slug(heading_text)
        cnt = slug_counts.get(base, 0)
        slug = base if cnt == 0 else f"{base}-{cnt}"
        slug_counts[base] = cnt + 1
        slugs.add(slug)
        headings.append(
            Heading(
                level=level,
                line=line_no,
                text=heading_text,
                slug=slug,
                has_body=has_body,
            )
        )

    non_ws = sum(1 for ch in text if not ch.isspace())
    return DocAnalysis(
        path=path,
        text=text,
        headings=headings,
        slugs=slugs,
        fence_langs=fence_langs,
        unclosed_fence_line=fence_open_line if in_fence else None,
        links=links,
        img_tag_count=img_tag_count,
        non_fence_lines=non_fence_lines,
        non_whitespace_chars=non_ws,
    )


def expected_en_rel_path(doc_name: str) -> str:
    if doc_name in ROOT_CANONICAL_DOCS:
        return f"../../../{doc_name}"
    return f"../../{doc_name}"


def expected_switcher_rel_path(
    from_locale: str, target_locale: str, doc_name: str
) -> str:
    if from_locale == "en":
        if doc_name in ROOT_CANONICAL_DOCS:
            return f"docs/i18n/{target_locale}/{doc_name}"
        return f"i18n/{target_locale}/{doc_name}"
    if target_locale == "en":
        return expected_en_rel_path(doc_name)
    return f"../{target_locale}/{doc_name}"


def is_pending_wave_b_target(resolved: Path, root: Path) -> bool:
    """Return True iff resolved path is an exact Wave B canonical doc path."""
    try:
        rel = resolved.relative_to(root)
    except ValueError:
        return False
    parts = rel.parts
    return (
        len(parts) == 4
        and parts[0] == "docs"
        and parts[1] == "i18n"
        and parts[2] in WAVE_B_LOCALE_SET
        and parts[3] in CANONICAL_DOCS
    )


def validate_language_switcher(
    locale: str,
    doc_name: str,
    analysis: DocAnalysis,
    rel_label: str,
    report: ValidationReport,
) -> None:
    """Ensure the complete 11-language switcher bar appears near the top of the doc."""
    top_lines = [line for line_no, line in analysis.non_fence_lines if line_no <= 45]
    top_text = "\n".join(top_lines)
    top_links = {ref.target for ref in analysis.links if ref.line <= 45}

    missing_names = [
        name for name in LOCALE_NATIVE_NAMES.values() if name not in top_text
    ]
    if missing_names:
        report.errors.append(
            f"{rel_label}: language switcher missing native locale label(s): "
            f"{', '.join(missing_names)}"
        )

    self_name = LOCALE_NATIVE_NAMES[locale]
    bold_md = f"**{self_name}**"
    bold_html = f"<strong>{self_name}</strong>"
    if bold_md not in top_text and bold_html not in top_text:
        report.errors.append(
            f"{rel_label}: current locale '{self_name}' must be bolded "
            f"({bold_md} or {bold_html}) in the top language switcher"
        )

    self_linked_re = re.compile(
        rf"(?:\[{re.escape(self_name)}\]\(|<a\s+[^>]*>\s*{re.escape(self_name)}\s*</a>)",
        re.IGNORECASE,
    )
    if self_linked_re.search(top_text):
        report.errors.append(
            f"{rel_label}: current locale '{self_name}' must be unlinked in the top language switcher"
        )

    for other in ALL_LOCALES:
        if other == locale:
            continue
        expected_target = expected_switcher_rel_path(locale, other, doc_name)
        other_name = LOCALE_NATIVE_NAMES[other]
        if expected_target not in top_links:
            report.errors.append(
                f"{rel_label}: language switcher missing '{other}' ({other_name}) link '{expected_target}'"
            )
            continue
        pair_re = re.compile(
            rf"(?:\[{re.escape(other_name)}\]\({re.escape(expected_target)}\)"
            rf"|<a\s+[^>]*href\s*=\s*[\"']{re.escape(expected_target)}[\"'][^>]*>\s*{re.escape(other_name)}\s*</a>)",
            re.IGNORECASE,
        )
        if not pair_re.search(top_text):
            report.errors.append(
                f"{rel_label}: language switcher label '{other_name}' is not paired with '{expected_target}'"
            )


def validate_links(
    analysis: DocAnalysis,
    root: Path,
    require_all: bool,
    rel_label: str,
    report: ValidationReport,
    slug_cache: dict[Path, set[str]],
) -> None:
    """Validate all local relative links, images, and intra-document anchors."""
    root_resolved = root.resolve()
    doc_dir = analysis.path.parent.resolve()

    for ref in analysis.links:
        target = ref.target
        if not target or target.startswith(("http://", "https://", "mailto:", "data:")):
            continue

        report.checked_links += 1

        # Intra-document anchor
        if target.startswith("#"):
            frag = target[1:]
            if frag not in analysis.slugs:
                report.errors.append(
                    f"{rel_label}:{ref.line}: broken intra-document anchor '{target}'"
                )
            continue

        # Split optional fragment/query
        path_part, _, frag_part = target.partition("#")
        path_part = path_part.split("?", 1)[0]

        if not path_part:
            continue

        if path_part.startswith("/"):
            report.errors.append(
                f"{rel_label}:{ref.line}: absolute local link '{target}' must be relative"
            )
            continue

        resolved = (doc_dir / path_part).resolve()
        try:
            resolved.relative_to(root_resolved)
        except ValueError:
            report.errors.append(
                f"{rel_label}:{ref.line}: link '{target}' escapes repository root"
            )
            continue

        if not resolved.exists():
            if not require_all and is_pending_wave_b_target(resolved, root_resolved):
                report.pending_wave_b_links += 1
                continue
            report.errors.append(
                f"{rel_label}:{ref.line}: broken relative target '{target}' "
                f"(resolved to '{resolved.relative_to(root_resolved)}')"
            )
            continue

        if frag_part and resolved.is_file() and resolved.suffix.lower() == ".md":
            target_slugs = slug_cache.get(resolved)
            if target_slugs is None:
                try:
                    t_text = resolved.read_text(encoding="utf-8")
                    target_slugs = analyze_document(resolved, t_text).slugs
                except OSError:
                    target_slugs = set()
                slug_cache[resolved] = target_slugs
            if target_slugs and frag_part not in target_slugs:
                report.errors.append(
                    f"{rel_label}:{ref.line}: broken cross-file anchor '{target}'"
                )


def count_backticked_matches(lines: list[tuple[int, str]], pattern: re.Pattern[str]) -> int:
    """Count regex matches occurring inside inline code spans across non-fenced lines."""
    total = 0
    for _, line in lines:
        i = 0
        n = len(line)
        while i < n:
            if line[i] == "`":
                j = i
                while j < n and line[j] == "`":
                    j += 1
                ticks = line[i:j]
                end = line.find(ticks, j)
                if end != -1:
                    span = line[j:end]
                    total += len(pattern.findall(span))
                    i = end + len(ticks)
                    continue
            i += 1
    return total


def validate_trademarks_and_placeholders(
    doc_name: str,
    en_analysis: DocAnalysis,
    tr_analysis: DocAnalysis,
    rel_label: str,
    report: ValidationReport,
) -> None:
    """Check source-conditional brand tokens, forbidden regressions, and placeholders."""
    for token in BRAND_TOKENS:
        if token in en_analysis.text and token not in tr_analysis.text:
            report.errors.append(
                f"{rel_label}: missing required verbatim token '{token}' "
                f"(present in canonical English {doc_name})"
            )

    if "Pulse" not in tr_analysis.text:
        report.errors.append(f"{rel_label}: missing required brand name 'Pulse'")

    # Forbidden: cosmic-applet-pulse anywhere
    for line_no, line in enumerate(tr_analysis.text.splitlines(), start=1):
        if FORBIDDEN_COSMIC_APPLET_RE.search(line):
            report.errors.append(
                f"{rel_label}:{line_no}: forbidden package/name regression 'cosmic-applet-pulse'"
            )

    # Forbidden: unbackticked COSMIC Pulse in prose; backticked count cannot exceed English
    # (which allows only the explicit negative-example mentions in CONTRIBUTING.md / PUBLISHING.md).
    en_backticked = count_backticked_matches(
        en_analysis.non_fence_lines, FORBIDDEN_COSMIC_PULSE_RE
    )
    tr_backticked = count_backticked_matches(
        tr_analysis.non_fence_lines, FORBIDDEN_COSMIC_PULSE_RE
    )
    for line_no, line in tr_analysis.non_fence_lines:
        prose_only = strip_inline_code(line)
        if FORBIDDEN_COSMIC_PULSE_RE.search(prose_only):
            report.errors.append(
                f"{rel_label}:{line_no}: forbidden trademark regression 'COSMIC Pulse' in prose"
            )
    if tr_backticked > en_backticked:
        report.errors.append(
            f"{rel_label}: forbidden 'COSMIC Pulse' count in inline code ({tr_backticked}) "
            f"exceeds canonical English negative-example count ({en_backticked})"
        )

    # Placeholder markers (outside fenced code blocks)
    en_placeholders = {
        m.group(0).upper()
        for _, line in en_analysis.non_fence_lines
        for m in PLACEHOLDER_RE.finditer(strip_inline_code(line))
    }
    for line_no, line in tr_analysis.non_fence_lines:
        prose = strip_inline_code(line)
        for m in PLACEHOLDER_RE.finditer(prose):
            if m.group(0).upper() not in en_placeholders:
                report.errors.append(
                    f"{rel_label}:{line_no}: untranslated placeholder marker '{m.group(0)}'"
                )


def validate_structural_parity(
    doc_name: str,
    en_analysis: DocAnalysis,
    tr_analysis: DocAnalysis,
    rel_label: str,
    report: ValidationReport,
) -> None:
    """Verify 1:1 heading sequence, code-block count/langs, images, and non-truncation."""
    if tr_analysis.unclosed_fence_line is not None:
        report.errors.append(
            f"{rel_label}:{tr_analysis.unclosed_fence_line}: unclosed fenced code block"
        )

    en_levels = [h.level for h in en_analysis.headings]
    tr_levels = [h.level for h in tr_analysis.headings]
    if tr_levels != en_levels:
        report.errors.append(
            f"{rel_label}: heading structure mismatch — expected {len(en_levels)} headings "
            f"with levels {en_levels}, got {len(tr_levels)} headings with levels {tr_levels}"
        )
    else:
        for en_h, tr_h in zip(en_analysis.headings, tr_analysis.headings):
            if en_h.has_body and not tr_h.has_body:
                report.errors.append(
                    f"{rel_label}:{tr_h.line}: section '{tr_h.text}' has empty body "
                    f"(canonical English section '{en_h.text}' is non-empty)"
                )

    if tr_analysis.fence_langs != en_analysis.fence_langs:
        report.errors.append(
            f"{rel_label}: fenced code block mismatch — expected {en_analysis.fence_langs}, "
            f"got {tr_analysis.fence_langs}"
        )

    if tr_analysis.img_tag_count != en_analysis.img_tag_count:
        report.errors.append(
            f"{rel_label}: HTML <img> tag count mismatch — expected {en_analysis.img_tag_count}, "
            f"got {tr_analysis.img_tag_count}"
        )

    if doc_name == "PERFORMANCE.md":
        for spdx_line in EXPECTED_PERFORMANCE_SPDX:
            if spdx_line not in tr_analysis.text:
                report.errors.append(
                    f"{rel_label}: missing SPDX/copyright header comment '{spdx_line}'"
                )

    # Guard against accidental truncation or aggressive summarization (CJK-safe floor: 35%)
    if en_analysis.non_whitespace_chars > 0:
        ratio = tr_analysis.non_whitespace_chars / en_analysis.non_whitespace_chars
        if ratio < 0.35:
            report.errors.append(
                f"{rel_label}: appears truncated ({tr_analysis.non_whitespace_chars} non-ws chars, "
                f"{ratio:.1%} of canonical English {en_analysis.non_whitespace_chars})"
            )


def load_canonical_analyses(root: Path, report: ValidationReport) -> dict[str, DocAnalysis]:
    analyses: dict[str, DocAnalysis] = {}
    for doc_name, rel_path in CANONICAL_DOCS.items():
        path = root / rel_path
        if not path.is_file():
            report.errors.append(f"Canonical English doc missing: {rel_path}")
            continue
        try:
            raw = path.read_bytes()
        except OSError as exc:
            report.errors.append(f"{rel_path}: unable to read file ({exc})")
            continue
        if b"\x00" in raw:
            report.errors.append(f"{rel_path}: contains NUL byte")
            continue
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError as exc:
            report.errors.append(f"{rel_path}: invalid UTF-8 ({exc})")
            continue
        if not text.strip():
            report.errors.append(f"{rel_path}: file is empty")
            continue
        if "\ufffd" in text:
            report.errors.append(
                f"{rel_path}: contains Unicode replacement character (U+FFFD)"
            )
        analyses[doc_name] = analyze_document(path, text)
    return analyses


def validate_canonical_english(
    canonical: dict[str, DocAnalysis],
    root: Path,
    require_all: bool,
    report: ValidationReport,
    slug_cache: dict[Path, set[str]],
) -> None:
    """Validate canonical English docs (11-language switcher, links, anchors, hygiene)."""
    for doc_name, rel_path in CANONICAL_DOCS.items():
        en_analysis = canonical[doc_name]
        report.checked_files += 1

        if en_analysis.unclosed_fence_line is not None:
            report.errors.append(
                f"{rel_path}:{en_analysis.unclosed_fence_line}: unclosed fenced code block"
            )

        validate_language_switcher("en", doc_name, en_analysis, rel_path, report)
        validate_links(
            en_analysis, root, require_all, rel_path, report, slug_cache
        )

        if doc_name == "PERFORMANCE.md":
            for spdx_line in EXPECTED_PERFORMANCE_SPDX:
                if spdx_line not in en_analysis.text:
                    report.errors.append(
                        f"{rel_path}: missing SPDX/copyright header comment '{spdx_line}'"
                    )

        for line_no, line in enumerate(en_analysis.text.splitlines(), start=1):
            if FORBIDDEN_COSMIC_APPLET_RE.search(line):
                report.errors.append(
                    f"{rel_path}:{line_no}: forbidden package/name regression 'cosmic-applet-pulse'"
                )
        for line_no, line in en_analysis.non_fence_lines:
            if FORBIDDEN_COSMIC_PULSE_RE.search(strip_inline_code(line)):
                report.errors.append(
                    f"{rel_path}:{line_no}: forbidden trademark regression 'COSMIC Pulse' in prose"
                )


def resolve_target_locales(
    root: Path, locales_arg: str | None, require_all: bool, report: ValidationReport
) -> list[str]:
    docs_i18n_dir = root / "docs" / "i18n"

    # Always flag unknown locale directories under docs/i18n/ if it exists.
    discovered: list[str] = []
    if docs_i18n_dir.is_dir():
        for entry in sorted(docs_i18n_dir.iterdir()):
            if entry.is_dir():
                if entry.name not in ALL_TARGET_LOCALE_SET:
                    report.errors.append(
                        f"docs/i18n/{entry.name}: unrecognized locale directory "
                        f"(expected one of {', '.join(ALL_TARGET_LOCALES)})"
                    )
                else:
                    discovered.append(entry.name)

    if require_all:
        return list(ALL_LOCALES)

    if locales_arg:
        raw_requested = [item.strip() for item in locales_arg.split(",") if item.strip()]
        requested = list(dict.fromkeys(raw_requested))
        invalid = [loc for loc in requested if loc not in ALL_LOCALE_SET]
        if invalid:
            report.errors.append(
                f"Unknown locale(s) in --locales: {', '.join(invalid)} "
                f"(valid: {', '.join(ALL_LOCALES)})"
            )
            return []
        return requested

    if not discovered:
        return []
    return ["en", *discovered]


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Validate Pulse Markdown documentation across canonical English "
            "and localized suites under docs/i18n/<locale>/."
        )
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Repository root directory (default: parent of scripts/).",
    )
    parser.add_argument(
        "--locales",
        type=str,
        default=None,
        help="Comma-separated list of locales to validate (e.g. en,de,es,fr,it,pt-BR).",
    )
    parser.add_argument(
        "--require-all",
        action="store_true",
        help=(
            "Require all 11 locales (canonical en + 10 localized suites) "
            "and disallow pending Wave B link targets."
        ),
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    root = args.root.resolve()
    report = ValidationReport()

    canonical = load_canonical_analyses(root, report)
    if len(canonical) != len(CANONICAL_DOCS):
        for err in report.errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    target_locales = resolve_target_locales(root, args.locales, args.require_all, report)
    if not target_locales and not report.errors:
        print(
            "ERROR: No localized documentation directories found under docs/i18n/ "
            "(pass --locales or --require-all to enforce presence).",
            file=sys.stderr,
        )
        return 1

    slug_cache: dict[Path, set[str]] = {
        analysis.path.resolve(): analysis.slugs for analysis in canonical.values()
    }

    for locale in target_locales:
        if locale == "en":
            validate_canonical_english(
                canonical, root, args.require_all, report, slug_cache
            )
            continue

        loc_dir = root / "docs" / "i18n" / locale
        if not loc_dir.is_dir():
            report.errors.append(f"docs/i18n/{locale}: locale directory missing")
            continue

        # Check unexpected extra markdown files
        for entry in sorted(loc_dir.iterdir()):
            if entry.is_file() and entry.name not in CANONICAL_DOCS:
                report.errors.append(
                    f"docs/i18n/{locale}/{entry.name}: unexpected file (expected only "
                    f"{', '.join(CANONICAL_DOCS.keys())})"
                )

        suite_combined_text: list[str] = []

        for doc_name in CANONICAL_DOCS:
            doc_path = loc_dir / doc_name
            rel_label = f"docs/i18n/{locale}/{doc_name}"
            if not doc_path.is_file():
                report.errors.append(f"{rel_label}: missing required translated document")
                continue

            try:
                raw = doc_path.read_bytes()
            except OSError as exc:
                report.errors.append(f"{rel_label}: unable to read file ({exc})")
                continue

            if b"\x00" in raw:
                report.errors.append(f"{rel_label}: contains NUL byte")
                continue

            try:
                text = raw.decode("utf-8")
            except UnicodeDecodeError as exc:
                report.errors.append(f"{rel_label}: invalid UTF-8 ({exc})")
                continue

            if not text.strip():
                report.errors.append(f"{rel_label}: file is empty")
                continue

            if "\ufffd" in text:
                report.errors.append(
                    f"{rel_label}: contains Unicode replacement character (U+FFFD)"
                )

            report.checked_files += 1
            suite_combined_text.append(text)
            tr_analysis = analyze_document(doc_path, text)
            slug_cache[doc_path.resolve()] = tr_analysis.slugs
            en_analysis = canonical[doc_name]

            validate_language_switcher(locale, doc_name, tr_analysis, rel_label, report)
            validate_links(
                tr_analysis, root, args.require_all, rel_label, report, slug_cache
            )
            validate_trademarks_and_placeholders(
                doc_name, en_analysis, tr_analysis, rel_label, report
            )
            validate_structural_parity(
                doc_name, en_analysis, tr_analysis, rel_label, report
            )

        combined = "\n".join(suite_combined_text)
        for token in SUITE_REQUIRED_TOKENS:
            if token not in combined:
                report.errors.append(
                    f"docs/i18n/{locale}: locale suite missing required token '{token}'"
                )

    for warn in report.warnings:
        print(f"WARN: {warn}", file=sys.stderr)

    if report.errors:
        for err in report.errors:
            print(f"ERROR: {err}", file=sys.stderr)
        print(
            f"FAILED: {len(report.errors)} error(s) across {len(target_locales)} locale(s) "
            f"({report.checked_files} files, {report.checked_links} local links checked).",
            file=sys.stderr,
        )
        return 1

    pending_note = (
        f", {report.pending_wave_b_links} pending Wave B link(s) allowed"
        if report.pending_wave_b_links
        else ""
    )
    print(
        f"OK: {len(target_locales)} locale(s) validated ({report.checked_files} files, "
        f"{report.checked_links} local links checked{pending_note}, 0 errors)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
