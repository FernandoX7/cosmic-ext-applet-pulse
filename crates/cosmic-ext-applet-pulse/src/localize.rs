// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Fluent localization infrastructure (`i18n-embed` + `rust-embed`) and shared
//! localized display helpers for Pulse (`cosmic-ext-applet-pulse`).

use std::sync::{LazyLock, OnceLock};

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::{DefaultLocalizer, DesktopLanguageRequester, LanguageLoader, Localizer};
use pulse_config::{
    ContrastRating, LayoutPreset, PaletteId, THEME_BUNDLE_SCHEMA_VERSION, ThemeBundleError,
    TopBarItem,
};
use rust_embed::RustEmbed;

/// Embedded Fluent `.ftl` translation catalogs from `<repo-root>/i18n`.
#[derive(RustEmbed)]
#[folder = "../../i18n"]
struct Localizations;

/// Global Fluent language loader initialized with the embedded English fallback bundle.
///
/// Unicode bidi isolation marks (`U+2068`/`U+2069`) are disabled so interpolated numeric
/// readouts, accessibility labels, and D-Bus notifications render cleanly without invisible
/// control characters.
pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader: FluentLanguageLoader = fluent_language_loader!();

    loader
        .load_fallback_language(&Localizations)
        .expect("Error while loading fallback language for Pulse");
    loader.set_use_isolating(false);

    loader
});

static LOCALIZATION_INITIALIZED: OnceLock<()> = OnceLock::new();

/// Look up a localized Fluent message by key with compile-time key and argument validation.
#[macro_export]
macro_rules! fl {
    ($message_id:literal) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id)
    }};
    ($message_id:literal, $($args:expr),* $(,)?) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id, $($args), *)
    }};
}

/// Returns the `Localizer` used to select desktop languages for Pulse.
pub fn localizer() -> Box<dyn Localizer> {
    Box::from(DefaultLocalizer::new(&*LANGUAGE_LOADER, &Localizations))
}

/// Initializes desktop locale negotiation once at application startup.
pub fn localize() {
    LOCALIZATION_INITIALIZED.get_or_init(|| {
        let localizer = localizer();
        let requested_languages = DesktopLanguageRequester::requested_languages();
        if let Err(error) = localizer.select(&requested_languages) {
            eprintln!("Error while loading language for Pulse: {error}");
        }
        LANGUAGE_LOADER.set_use_isolating(false);
    });
}

/// Localized display label for a WCAG [`ContrastRating`].
pub fn contrast_rating_label(rating: ContrastRating) -> String {
    match rating {
        ContrastRating::AAA => fl!("contrast-aaa"),
        ContrastRating::AA => fl!("contrast-aa"),
        ContrastRating::LargeAA => fl!("contrast-aa-large"),
        ContrastRating::Low => fl!("contrast-low"),
    }
}

/// Localized display name for a curated [`PaletteId`].
pub fn palette_display_name(palette: PaletteId) -> String {
    match palette {
        PaletteId::SystemNative => fl!("palette-system-native"),
        PaletteId::TealAmber => fl!("palette-teal-amber"),
        PaletteId::CatppuccinMocha => fl!("palette-catppuccin-mocha"),
        PaletteId::CatppuccinLatte => fl!("palette-catppuccin-latte"),
        PaletteId::NordFrost => fl!("palette-nord-frost"),
        PaletteId::TokyoNight => fl!("palette-tokyo-night"),
        PaletteId::Dracula => fl!("palette-dracula"),
        PaletteId::Gruvbox => fl!("palette-gruvbox"),
        PaletteId::RosePine => fl!("palette-rose-pine"),
        PaletteId::Solarized => fl!("palette-solarized"),
        PaletteId::ThermalHeatmap => fl!("palette-thermal-heatmap"),
        PaletteId::Monochrome => fl!("palette-monochrome"),
        PaletteId::CyberpunkNeon => fl!("palette-cyberpunk-neon"),
    }
}

/// Localized category display name for a [`TopBarItem`].
pub fn top_bar_item_display_name(item: &TopBarItem) -> String {
    match item {
        TopBarItem::Cpu(_) => fl!("item-category-cpu"),
        TopBarItem::Gpu(_) => fl!("item-category-gpu"),
        TopBarItem::Memory(_) => fl!("item-category-memory"),
        TopBarItem::FanSensor(_) => fl!("item-category-fan-sensor"),
        TopBarItem::Storage(_) => fl!("item-category-storage"),
        TopBarItem::Network(_) => fl!("item-category-network"),
        TopBarItem::Battery(_) => fl!("item-category-battery"),
        TopBarItem::Separator(_) => fl!("item-category-separator"),
    }
}

/// Localized display name for a top-bar [`LayoutPreset`].
pub fn layout_preset_display_name(preset: LayoutPreset) -> String {
    match preset {
        LayoutPreset::Minimalist => fl!("preset-minimalist"),
        LayoutPreset::PerformancePro => fl!("preset-performance-pro"),
        LayoutPreset::ThermalWatcher => fl!("preset-thermal-watcher"),
        LayoutPreset::PowerBar => fl!("preset-power-bar"),
        LayoutPreset::MicroRingsOnly => fl!("preset-micro-rings-only"),
    }
}

/// Localized user-facing message for a [`ThemeBundleError`].
pub fn theme_bundle_error_message(err: &ThemeBundleError) -> String {
    match err {
        ThemeBundleError::InputTooLarge { bytes, max } => fl!(
            "applet-theme-bundle-err-too-large",
            bytes = format!("{bytes}"),
            max = format!("{max}")
        ),
        ThemeBundleError::UnsupportedSchemaVersion(version) => fl!(
            "applet-theme-bundle-err-schema",
            version = format!("{version}"),
            supported = format!("{THEME_BUNDLE_SCHEMA_VERSION}")
        ),
        ThemeBundleError::InvalidName(reason) => {
            let reason_str: &str = reason;
            fl!("applet-theme-bundle-err-invalid-name", reason = reason_str)
        }
        ThemeBundleError::InvalidAuthor(reason) => {
            let reason_str: &str = reason;
            fl!(
                "applet-theme-bundle-err-invalid-author",
                reason = reason_str
            )
        }
        ThemeBundleError::InvalidContrastRatio(value) => fl!(
            "applet-theme-bundle-err-invalid-contrast",
            value = format!("{value}")
        ),
        ThemeBundleError::InvalidAlpha { field, value } => fl!(
            "applet-theme-bundle-err-invalid-alpha",
            field = field.as_str(),
            value = format!("{value}")
        ),
        ThemeBundleError::RonEncode(msg) => {
            fl!("applet-theme-bundle-err-ron-encode", error = msg.as_str())
        }
        ThemeBundleError::RonDecode(msg) => {
            fl!("applet-theme-bundle-err-ron-decode", error = msg.as_str())
        }
        ThemeBundleError::JsonEncode(msg) => {
            fl!("applet-theme-bundle-err-json-encode", error = msg.as_str())
        }
        ThemeBundleError::JsonDecode(msg) => {
            fl!("applet-theme-bundle-err-json-decode", error = msg.as_str())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet, HashMap};

    use i18n_embed::unic_langid::LanguageIdentifier;
    use pulse_config::{
        BatteryPillConfig, CpuPillConfig, FanSensorPillConfig, GpuPillConfig, MemoryPillConfig,
        NetworkPillConfig, SeparatorStyle, StoragePillConfig,
    };

    use super::*;

    const DOMAIN_FTL_SUFFIX: &str = "/cosmic_ext_applet_pulse.ftl";
    const WAVE1_LOCALES: &[&str] = &[
        "en", "de", "es", "fr", "it", "ja", "ko", "pl", "pt-BR", "ru", "zh-Hans",
    ];
    const PANEL_STR_MAX_BYTES: usize = 32;
    const A11Y_STR_MAX_BYTES: usize = 64;

    const PANEL_PILL_PREFIX_KEYS: &[&str] = &[
        "panel-pill-cpu",
        "panel-pill-gpu",
        "panel-pill-memory",
        "panel-pill-sensor",
        "panel-pill-fan",
        "panel-pill-storage",
        "panel-pill-network",
        "panel-pill-battery",
    ];

    const HEADER_TAB_BUDGETS: &[(&str, u16)] = &[
        ("header-tab-overview", 62),
        ("header-tab-cpu", 32),
        ("header-tab-gpu", 32),
        ("header-tab-fans", 58),
        ("header-tab-storage", 57),
        ("header-tab-memory", 59),
        ("header-tab-net", 36),
        ("header-tab-power", 49),
    ];

    const SETTINGS_TAB_KEYS: &[&str] = &[
        "settings-tab-top-bar",
        "settings-tab-colors",
        "settings-tab-sensors",
        "settings-tab-alerts",
        "settings-tab-general",
    ];

    const HEADER_TOOLTIP_KEYS: &[&str] = &[
        "header-pause-tooltip",
        "header-pause-resume-tooltip",
        "header-settings-tooltip",
        "header-settings-tooltip-active",
        "header-close-tooltip",
    ];

    const PLURAL_TEST_COUNTS: &[u32] = &[0, 1, 2, 3, 4, 5, 11, 21, 22, 100];

    fn assert_clean_rendered_message(key: &str, value: &str) {
        assert_ne!(value, "", "message `{key}` rendered empty");
        assert!(
            !value.contains("No localization for id"),
            "message `{key}` hit missing-localization fallback: {value:?}"
        );
        assert!(
            !value.contains('\u{2068}') && !value.contains('\u{2069}'),
            "message `{key}` contains unexpected bidi isolation marks: {value:?}"
        );
    }

    fn assert_clean_no_leaks(locale: &str, key: &str, value: &str) {
        assert_clean_rendered_message(&format!("{locale}/{key}"), value);
        assert!(
            !value.contains('{') && !value.contains('}') && !value.contains("{$"),
            "message `{locale}/{key}` leaked unresolved placeholder braces: {value:?}"
        );
    }

    const fn is_east_asian_wide(ch: char) -> bool {
        let cp = ch as u32;
        matches!(
            cp,
            0x1100..=0x115F
                | 0x2329..=0x232A
                | 0x2E80..=0x303E
                | 0x3040..=0xA4CF
                | 0xA960..=0xA97F
                | 0xAC00..=0xD7A3
                | 0xF900..=0xFAFF
                | 0xFE10..=0xFE19
                | 0xFE30..=0xFE6F
                | 0xFF01..=0xFF60
                | 0xFFE0..=0xFFE6
                | 0x20000..=0x3FFFD
        )
    }

    fn estimate_text_width_px(text: &str) -> f32 {
        let mut width = 0.0_f32;
        for ch in text.chars() {
            if is_east_asian_wide(ch) {
                width += 11.0;
            } else if matches!(
                ch,
                'i' | 'l' | 'I' | '.' | '-' | ' ' | 't' | 'f' | 'j' | 'r'
            ) {
                width += 3.8;
            } else {
                width += 6.5;
            }
        }
        width
    }

    fn discovered_embedded_locales() -> Vec<(String, LanguageIdentifier, String)> {
        let mut locales = Vec::new();
        for asset_path in Localizations::iter() {
            if let Some(locale_str) = asset_path.strip_suffix(DOMAIN_FTL_SUFFIX)
                && !locale_str.contains('/')
            {
                let lang_id: LanguageIdentifier = locale_str.parse().unwrap_or_else(|err| {
                    panic!(
                        "embedded i18n directory `{locale_str}` is not a valid BCP-47 tag: {err}"
                    )
                });
                locales.push((locale_str.to_owned(), lang_id, asset_path.into_owned()));
            }
        }
        locales.sort_by(|a, b| (a.0 != "en", &a.0).cmp(&(b.0 != "en", &b.0)));
        let found_codes: BTreeSet<&str> =
            locales.iter().map(|(code, _, _)| code.as_str()).collect();
        let expected_codes: BTreeSet<&str> = WAVE1_LOCALES.iter().copied().collect();
        assert_eq!(
            found_codes, expected_codes,
            "embedded locales must match the exact 11 Wave-1 locale set"
        );
        locales
    }

    fn update_brace_depth(line: &str, mut depth: i32, mut in_string: bool) -> (i32, bool) {
        let mut escaped = false;
        for ch in line.chars() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }
            if ch == '"' && depth > 0 {
                in_string = true;
            } else if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth = (depth - 1).max(0);
            }
        }
        (depth, in_string)
    }

    fn extract_vars_from_text(text: &str, vars: &mut BTreeSet<String>) {
        let bytes = text.as_bytes();
        let mut depth = 0_i32;
        let mut in_string = false;
        let mut escaped = false;
        let mut i = 0;

        while i < bytes.len() {
            let b = bytes[i];
            if in_string {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    in_string = false;
                }
                i += 1;
                continue;
            }
            if b == b'"' && depth > 0 {
                in_string = true;
                i += 1;
                continue;
            }
            if b == b'{' {
                depth += 1;
                i += 1;
                continue;
            }
            if b == b'}' {
                depth = (depth - 1).max(0);
                i += 1;
                continue;
            }
            if b == b'$' && depth > 0 {
                let start = i + 1;
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric()
                        || bytes[end] == b'_'
                        || bytes[end] == b'-')
                {
                    end += 1;
                }
                if end > start {
                    vars.insert(text[start..end].to_owned());
                }
                i = end;
                continue;
            }
            i += 1;
        }
    }

    fn parse_ftl_keys_and_vars(
        raw: &str,
        locale: &str,
    ) -> (
        BTreeSet<String>,
        Vec<String>,
        BTreeMap<String, BTreeSet<String>>,
    ) {
        let mut declared_keys = BTreeSet::new();
        let mut zero_arg_keys = Vec::new();
        let mut param_keys: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        let mut current_key: Option<String> = None;
        let mut current_buf = String::new();
        let mut brace_depth = 0_i32;
        let mut in_string = false;

        let flush = |key: &mut Option<String>,
                     buf: &mut String,
                     zero_args: &mut Vec<String>,
                     params: &mut BTreeMap<String, BTreeSet<String>>| {
            if let Some(k) = key.take() {
                let mut vars = BTreeSet::new();
                extract_vars_from_text(buf, &mut vars);
                if vars.is_empty() {
                    zero_args.push(k);
                } else {
                    params.insert(k, vars);
                }
                buf.clear();
            }
        };

        for line in raw.lines() {
            let trimmed = line.trim_start();
            if trimmed.is_empty() {
                continue;
            }
            if brace_depth == 0 && trimmed.starts_with('#') {
                flush(
                    &mut current_key,
                    &mut current_buf,
                    &mut zero_arg_keys,
                    &mut param_keys,
                );
                continue;
            }
            if brace_depth > 0 || line.starts_with(' ') || line.starts_with('\t') {
                current_buf.push('\n');
                current_buf.push_str(line);
                (brace_depth, in_string) = update_brace_depth(line, brace_depth, in_string);
                continue;
            }
            if let Some((key, rhs)) = line.split_once('=') {
                let key = key.trim();
                if !key.is_empty() && !key.starts_with('-') && !key.starts_with('.') {
                    flush(
                        &mut current_key,
                        &mut current_buf,
                        &mut zero_arg_keys,
                        &mut param_keys,
                    );
                    assert!(
                        declared_keys.insert(key.to_owned()),
                        "duplicate Fluent message key `{key}` in locale `{locale}`"
                    );
                    current_key = Some(key.to_owned());
                    current_buf.push_str(rhs);
                    (brace_depth, in_string) = update_brace_depth(rhs, 0, false);
                }
            }
        }
        flush(
            &mut current_key,
            &mut current_buf,
            &mut zero_arg_keys,
            &mut param_keys,
        );
        assert_eq!(
            brace_depth, 0,
            "unbalanced braces at EOF in locale `{locale}`"
        );

        (declared_keys, zero_arg_keys, param_keys)
    }

    fn load_isolated_locale(lang: &LanguageIdentifier, locale: &str) -> FluentLanguageLoader {
        let loader: FluentLanguageLoader = fluent_language_loader!();
        loader
            .load_languages(&Localizations, std::slice::from_ref(lang))
            .unwrap_or_else(|err| panic!("failed to load embedded locale `{locale}`: {err}"));
        loader.set_use_isolating(false);
        loader
    }

    fn assert_locale_byte_and_width_budgets(loader: &FluentLanguageLoader, locale: &str) {
        assert_eq!(
            loader.get("app-name"),
            "Pulse",
            "locale `{locale}` must keep `app-name = Pulse`"
        );

        // PanelStr (FixedStr<32> <= 32 UTF-8 bytes) & A11yStr (FixedStr<64> <= 64 UTF-8 bytes).
        let gpu_sleeping = loader.get("panel-gpu-sleeping");
        assert!(
            gpu_sleeping.len() <= PANEL_STR_MAX_BYTES,
            "locale `{locale}` `panel-gpu-sleeping` = {gpu_sleeping:?} exceeds {PANEL_STR_MAX_BYTES} UTF-8 bytes"
        );

        for &prefix_key in PANEL_PILL_PREFIX_KEYS {
            let prefix = loader.get(prefix_key);
            assert!(
                prefix.len() <= PANEL_STR_MAX_BYTES,
                "locale `{locale}` `{prefix_key}` = {prefix:?} is {} UTF-8 bytes (max {PANEL_STR_MAX_BYTES})",
                prefix.len()
            );

            let telemetry_a11y =
                i18n_embed_fl::fl!(loader, "panel-a11y-telemetry", prefix = prefix.as_str());
            assert_clean_no_leaks(locale, "panel-a11y-telemetry", &telemetry_a11y);
            assert!(
                telemetry_a11y.len() <= A11Y_STR_MAX_BYTES,
                "locale `{locale}` `panel-a11y-telemetry` with `{prefix_key}` -> {telemetry_a11y:?} is {} UTF-8 bytes (max {A11Y_STR_MAX_BYTES})",
                telemetry_a11y.len()
            );

            let disabled_a11y =
                i18n_embed_fl::fl!(loader, "panel-a11y-disabled", prefix = prefix.as_str());
            assert_clean_no_leaks(locale, "panel-a11y-disabled", &disabled_a11y);
            assert!(
                disabled_a11y.len() <= A11Y_STR_MAX_BYTES,
                "locale `{locale}` `panel-a11y-disabled` with `{prefix_key}` -> {disabled_a11y:?} is {} UTF-8 bytes (max {A11Y_STR_MAX_BYTES})",
                disabled_a11y.len()
            );
        }

        // Header 8-tab bar width budget (398.0 px available across HEADER_TAB_BUDGETS portions).
        let total_portions: u32 = HEADER_TAB_BUDGETS.iter().map(|&(_, p)| u32::from(p)).sum();
        let available_px = 398.0_f32;
        for &(tab_key, portion) in HEADER_TAB_BUDGETS {
            let label = loader.get(tab_key);
            #[allow(clippy::cast_precision_loss)]
            let slot_px = available_px * (f32::from(portion) / total_portions as f32);
            let required_px = estimate_text_width_px(&label) + 4.0;
            assert!(
                required_px <= slot_px,
                "locale `{locale}` header tab `{tab_key}` = {label:?} needs {required_px:.1}px > slot {slot_px:.1}px"
            );
        }

        // Settings 5 sub-tabs (80.8 px equal slot width).
        let settings_slot_px = 80.8_f32;
        for &tab_key in SETTINGS_TAB_KEYS {
            let label = loader.get(tab_key);
            let required_px = estimate_text_width_px(&label) + 4.0;
            assert!(
                required_px <= settings_slot_px,
                "locale `{locale}` settings tab `{tab_key}` = {label:?} needs {required_px:.1}px > slot {settings_slot_px:.1}px"
            );
        }

        // Header tooltips left of pause button inside 440 px popover (294.0 px max).
        let tooltip_max_px = 294.0_f32;
        for &tip_key in HEADER_TOOLTIP_KEYS {
            let tip = loader.get(tip_key);
            let required_px = estimate_text_width_px(&tip) + 12.0;
            assert!(
                required_px <= tooltip_max_px,
                "locale `{locale}` tooltip `{tip_key}` = {tip:?} needs {required_px:.1}px > max {tooltip_max_px:.1}px"
            );
        }
    }

    #[allow(clippy::too_many_lines)]
    fn assert_all_24_plural_keys_for_count(loader: &FluentLanguageLoader, locale: &str, n: u32) {
        let cases: [(&str, String); 24] = [
            (
                "overview-cpu-a11y-cores",
                i18n_embed_fl::fl!(loader, "overview-cpu-a11y-cores", count = n),
            ),
            (
                "overview-storage-more-mounts",
                i18n_embed_fl::fl!(loader, "overview-storage-more-mounts", count = n),
            ),
            (
                "overview-storage-a11y-mounts-peak",
                i18n_embed_fl::fl!(
                    loader,
                    "overview-storage-a11y-mounts-peak",
                    count = n,
                    percent = "92%",
                    mount = "/home"
                ),
            ),
            (
                "overview-storage-a11y-udisks-drives",
                i18n_embed_fl::fl!(loader, "overview-storage-a11y-udisks-drives", count = n),
            ),
            (
                "tab-net-empty-filtered-virtual",
                i18n_embed_fl::fl!(loader, "tab-net-empty-filtered-virtual", count = n),
            ),
            (
                "tab-net-empty-filtered-vpn",
                i18n_embed_fl::fl!(loader, "tab-net-empty-filtered-vpn", count = n),
            ),
            (
                "tab-net-filter-virtual-a11y-hide",
                i18n_embed_fl::fl!(loader, "tab-net-filter-virtual-a11y-hide", count = n),
            ),
            (
                "tab-net-filter-virtual-a11y-show",
                i18n_embed_fl::fl!(loader, "tab-net-filter-virtual-a11y-show", count = n),
            ),
            (
                "tab-net-filter-vpn-a11y-hide",
                i18n_embed_fl::fl!(loader, "tab-net-filter-vpn-a11y-hide", count = n),
            ),
            (
                "tab-net-filter-vpn-a11y-show",
                i18n_embed_fl::fl!(loader, "tab-net-filter-vpn-a11y-show", count = n),
            ),
            (
                "tab-power-cycles-count",
                i18n_embed_fl::fl!(loader, "tab-power-cycles-count", count = n),
            ),
            (
                "tab-sensors-empty-all-hidden-subtitle",
                i18n_embed_fl::fl!(loader, "tab-sensors-empty-all-hidden-subtitle", count = n),
            ),
            (
                "tab-sensors-hidden-count",
                i18n_embed_fl::fl!(loader, "tab-sensors-hidden-count", count = n),
            ),
            (
                "tab-sensors-fans-count",
                i18n_embed_fl::fl!(loader, "tab-sensors-fans-count", count = n),
            ),
            (
                "tab-sensors-chip-sensor-count",
                i18n_embed_fl::fl!(loader, "tab-sensors-chip-sensor-count", count = n),
            ),
            (
                "tab-storage-mounts-count",
                i18n_embed_fl::fl!(loader, "tab-storage-mounts-count", count = n),
            ),
            (
                "tab-cpu-core-count",
                i18n_embed_fl::fl!(loader, "tab-cpu-core-count", count = n),
            ),
            (
                "tab-cpu-per-core-summary-sensors",
                i18n_embed_fl::fl!(
                    loader,
                    "tab-cpu-per-core-summary-sensors",
                    cores = "16c",
                    count = n
                ),
            ),
            (
                "tab-memory-zram-device-count",
                i18n_embed_fl::fl!(loader, "tab-memory-zram-device-count", count = n),
            ),
            (
                "settings-colors-modules-count",
                i18n_embed_fl::fl!(loader, "settings-colors-modules-count", count = n),
            ),
            (
                "settings-top-bar-items-count",
                i18n_embed_fl::fl!(loader, "settings-top-bar-items-count", count = n),
            ),
            (
                "settings-top-bar-decimals-desc",
                i18n_embed_fl::fl!(loader, "settings-top-bar-decimals-desc", count = n),
            ),
            (
                "settings-sensors-search-summary",
                i18n_embed_fl::fl!(
                    loader,
                    "settings-sensors-search-summary",
                    matching = 3_u32,
                    total = n,
                    nics = n
                ),
            ),
            (
                "settings-alerts-rule-count",
                i18n_embed_fl::fl!(loader, "settings-alerts-rule-count", count = n),
            ),
        ];

        for (key, rendered) in cases {
            assert_clean_no_leaks(locale, &format!("{key}(n={n})"), &rendered);
        }
    }

    #[test]
    fn english_ftl_asset_is_embedded_and_parses_with_zero_errors() {
        let asset = Localizations::get("en/cosmic_ext_applet_pulse.ftl")
            .expect("en/cosmic_ext_applet_pulse.ftl must be embedded");
        let raw = std::str::from_utf8(asset.data.as_ref()).expect("FTL file must be valid UTF-8");

        let mut declared_keys = BTreeSet::new();
        let mut zero_arg_keys = Vec::new();
        let mut current_key: Option<String> = None;
        let mut current_has_placeable = false;

        let flush_key =
            |key: &mut Option<String>, has_placeable: &mut bool, zero_args: &mut Vec<String>| {
                if let Some(k) = key.take()
                    && !*has_placeable
                {
                    zero_args.push(k);
                }
                *has_placeable = false;
            };

        for line in raw.lines() {
            let trimmed = line.trim_start();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if line.starts_with(' ') || line.starts_with('\t') {
                if line.contains("{ $") || line.contains("{$") {
                    current_has_placeable = true;
                }
                continue;
            }
            if let Some((key, rhs)) = line.split_once('=') {
                let key = key.trim();
                if !key.is_empty() && !key.starts_with('-') && !key.starts_with('.') {
                    flush_key(
                        &mut current_key,
                        &mut current_has_placeable,
                        &mut zero_arg_keys,
                    );
                    assert!(
                        declared_keys.insert(key.to_owned()),
                        "duplicate Fluent message key `{key}` in cosmic_ext_applet_pulse.ftl"
                    );
                    current_key = Some(key.to_owned());
                    current_has_placeable = rhs.contains("{ $") || rhs.contains("{$");
                }
            }
        }
        flush_key(
            &mut current_key,
            &mut current_has_placeable,
            &mut zero_arg_keys,
        );

        assert!(
            declared_keys.len() >= 1_000,
            "expected comprehensive English FTL catalog, found {} keys",
            declared_keys.len()
        );

        let fallback = LANGUAGE_LOADER.fallback_language();
        let parsed_keys: BTreeSet<String> = LANGUAGE_LOADER.with_message_iter(fallback, |iter| {
            iter.map(|msg| msg.id.name.to_owned()).collect()
        });

        assert_eq!(
            parsed_keys, declared_keys,
            "every declared FTL key must parse cleanly without syntax errors"
        );

        // Verify every zero-argument message formats cleanly with zero Fluent runtime errors.
        assert!(
            !zero_arg_keys.is_empty(),
            "catalog must contain zero-argument messages"
        );
        for key in &zero_arg_keys {
            let rendered = LANGUAGE_LOADER
                .with_fluent_message_and_bundle(key, |msg, bundle| {
                    let pattern = msg.value().expect("zero-arg message must have a value");
                    let mut errors = Vec::new();
                    let out = bundle.format_pattern(pattern, None, &mut errors);
                    assert!(
                        errors.is_empty(),
                        "Fluent formatting errors for `{key}`: {errors:?}"
                    );
                    out.into_owned()
                })
                .unwrap_or_else(|| panic!("missing parsed Fluent message `{key}`"));
            assert_clean_rendered_message(key, &rendered);
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn parameterized_messages_across_all_views_render_without_fallback_placeholders() {
        let cases = [
            ("app-name", fl!("app-name"), "Pulse"),
            (
                "header-tab-desc-selected",
                fl!("header-tab-desc-selected", label = "CPU"),
                "CPU tab, selected",
            ),
            (
                "panel-a11y-telemetry",
                fl!("panel-a11y-telemetry", prefix = "GPU"),
                "GPU telemetry",
            ),
            (
                "applet-copied-hex",
                fl!("applet-copied-hex", hex = "#00C8B4"),
                "Copied #00C8B4 to clipboard",
            ),
            (
                "alerts-cpu-usage-warn-body",
                fl!("alerts-cpu-usage-warn-body", usage = "88", threshold = "85"),
                "CPU utilization reached 88% (warning ≥ 85%)",
            ),
            (
                "alerts-disk-usage-critical-body",
                fl!(
                    "alerts-disk-usage-critical-body",
                    mount = "/home",
                    usage = "96",
                    threshold = "95",
                ),
                "Filesystem /home is 96% full (critical ≥ 95%)",
            ),
            (
                "overview-cpu-cores-online-compact",
                fl!("overview-cpu-cores-online-compact", online = 24, total = 24),
                "24/24c",
            ),
            (
                "overview-gpu-drm-title-driver",
                fl!(
                    "overview-gpu-drm-title-driver",
                    vendor = "Intel",
                    driver = "xe"
                ),
                "Intel GPU · xe",
            ),
            (
                "tab-cpu-cores-online",
                fl!("tab-cpu-cores-online", online = 16, total = 16),
                "16/16 online",
            ),
            (
                "tab-gpu-pill-with-state",
                fl!(
                    "tab-gpu-pill-with-state",
                    name = "RTX 5090",
                    state = "D3cold"
                ),
                "RTX 5090 · D3cold",
            ),
            (
                "tab-memory-slab-with-recl",
                fl!(
                    "tab-memory-slab-with-recl",
                    total = "1.2 GiB",
                    recl = "900 MiB"
                ),
                "1.2 GiB (900 MiB recl.)",
            ),
            (
                "tab-net-empty-filtered-both",
                fl!(
                    "tab-net-empty-filtered-both",
                    virtual_count = 3,
                    vpn_count = 1,
                ),
                "3 virtual and 1 VPN interfaces are hidden. Use the filter buttons above to display them.",
            ),
            (
                "tab-power-battery-numbered",
                fl!("tab-power-battery-numbered", index = 1),
                "Battery 1",
            ),
            (
                "tab-sensors-empty-all-hidden-subtitle (one)",
                fl!("tab-sensors-empty-all-hidden-subtitle", count = 1),
                "The 1 detected hwmon sensor is currently hidden in your configuration.",
            ),
            (
                "tab-sensors-empty-all-hidden-subtitle (other)",
                fl!("tab-sensors-empty-all-hidden-subtitle", count = 5),
                "All 5 detected hwmon sensors are currently hidden in your configuration.",
            ),
            (
                "tab-storage-smart-warning",
                fl!("tab-storage-smart-warning", details = "wear 92%"),
                "Warning: wear 92%",
            ),
            (
                "settings-tab-selected-desc",
                fl!("settings-tab-selected-desc", section = "Colors"),
                "Colors settings section, selected",
            ),
            (
                "color-studio-target-global",
                fl!("color-studio-target-global", element = "Accent"),
                "Global · Accent",
            ),
        ];

        for (key, rendered, expected) in cases {
            assert_clean_rendered_message(key, &rendered);
            assert!(
                !rendered.contains('{') && !rendered.contains('}'),
                "message `{key}` leaked unresolved placeholder braces: {rendered:?}"
            );
            assert_eq!(rendered, expected, "unexpected rendering for `{key}`");
        }
    }

    #[test]
    fn enum_display_helpers_and_localizer_select_english_cleanly() {
        // Test desktop language selection against an isolated loader instance so parallel
        // test threads never observe an intermediate `use_isolating = true` swap on the global static.
        let isolated_loader: FluentLanguageLoader = fluent_language_loader!();
        let isolated_localizer = DefaultLocalizer::new(&isolated_loader, &Localizations);
        let selected = isolated_localizer
            .select(&[isolated_loader.fallback_language().clone()])
            .expect("English fallback language must select cleanly");
        assert!(
            !selected.is_empty(),
            "localizer must load at least the fallback English bundle"
        );
        isolated_loader.set_use_isolating(false);
        assert_eq!(isolated_loader.get("app-name"), "Pulse");

        // Also ensure `localizer()` factory constructs cleanly without mutating global state.
        let _factory_localizer = localizer();

        for palette in PaletteId::ALL {
            let label = palette_display_name(palette);
            assert_clean_rendered_message("palette", &label);
        }

        for preset in LayoutPreset::ALL {
            let label = layout_preset_display_name(preset);
            assert_clean_rendered_message("preset", &label);
        }

        for rating in [
            ContrastRating::AAA,
            ContrastRating::AA,
            ContrastRating::LargeAA,
            ContrastRating::Low,
        ] {
            let label = contrast_rating_label(rating);
            assert_clean_rendered_message("contrast", &label);
        }

        let all_items = [
            TopBarItem::Cpu(CpuPillConfig::default()),
            TopBarItem::Gpu(GpuPillConfig::default()),
            TopBarItem::Memory(MemoryPillConfig::default()),
            TopBarItem::FanSensor(FanSensorPillConfig::default()),
            TopBarItem::Storage(StoragePillConfig::default()),
            TopBarItem::Network(NetworkPillConfig::default()),
            TopBarItem::Battery(BatteryPillConfig::default()),
            TopBarItem::Separator(SeparatorStyle::Gap),
        ];
        for item in &all_items {
            let label = top_bar_item_display_name(item);
            assert_clean_rendered_message("top-bar-item", &label);
        }

        let bundle_errors = [
            ThemeBundleError::InputTooLarge {
                bytes: 70_000,
                max: 65_536,
            },
            ThemeBundleError::UnsupportedSchemaVersion(99),
            ThemeBundleError::InvalidName("empty"),
            ThemeBundleError::InvalidAuthor("too long"),
            ThemeBundleError::InvalidContrastRatio(0.5),
            ThemeBundleError::InvalidAlpha {
                field: "default_graph_fill_alpha".to_owned(),
                value: 1.5,
            },
            ThemeBundleError::RonEncode("encode err".to_owned()),
            ThemeBundleError::RonDecode("decode err".to_owned()),
            ThemeBundleError::JsonEncode("json encode err".to_owned()),
            ThemeBundleError::JsonDecode("json decode err".to_owned()),
        ];
        for err in &bundle_errors {
            let rendered = theme_bundle_error_message(err);
            assert_clean_rendered_message("theme-bundle-error", &rendered);
            assert!(
                !rendered.contains('{') && !rendered.contains('}'),
                "theme bundle error leaked unresolved placeholder: {rendered:?}"
            );
        }
    }

    #[test]
    fn all_embedded_locales_parse_and_match_english_keys() {
        let en_asset = Localizations::get("en/cosmic_ext_applet_pulse.ftl")
            .expect("en/cosmic_ext_applet_pulse.ftl must be embedded");
        let en_raw = std::str::from_utf8(en_asset.data.as_ref()).expect("en FTL must be UTF-8");
        let (en_keys, _, _) = parse_ftl_keys_and_vars(en_raw, "en");
        assert!(
            en_keys.len() >= 1_000,
            "expected comprehensive English FTL catalog, found {} keys",
            en_keys.len()
        );

        let embedded = discovered_embedded_locales();
        for (locale, lang, asset_path) in &embedded {
            let asset = Localizations::get(asset_path)
                .unwrap_or_else(|| panic!("missing embedded asset `{asset_path}`"));
            let raw = std::str::from_utf8(asset.data.as_ref())
                .unwrap_or_else(|err| panic!("embedded `{asset_path}` is not valid UTF-8: {err}"));
            let (declared_keys, _, _) = parse_ftl_keys_and_vars(raw, locale);
            assert_eq!(
                declared_keys, en_keys,
                "locale `{locale}` declared keys must match English keys 1:1"
            );

            let isolated_loader = load_isolated_locale(lang, locale);
            let parsed_vec: Vec<String> = isolated_loader.with_message_iter(lang, |iter| {
                iter.map(|msg| msg.id.name.to_owned()).collect()
            });
            let parsed_keys: BTreeSet<String> = parsed_vec.iter().cloned().collect();
            assert_eq!(
                parsed_vec.len(),
                parsed_keys.len(),
                "locale `{locale}` contains duplicate parsed Fluent message IDs"
            );
            assert_eq!(
                parsed_keys, declared_keys,
                "locale `{locale}` must parse every declared FTL key with zero syntax errors"
            );
            assert_eq!(
                parsed_keys, en_keys,
                "locale `{locale}` parsed keys must match English keys 1:1"
            );

            assert_locale_byte_and_width_budgets(&isolated_loader, locale);
        }
    }

    #[test]
    fn all_embedded_locales_format_every_key_and_plural_counts_cleanly() {
        let en_asset = Localizations::get("en/cosmic_ext_applet_pulse.ftl")
            .expect("en/cosmic_ext_applet_pulse.ftl must be embedded");
        let en_raw = std::str::from_utf8(en_asset.data.as_ref()).expect("en FTL must be UTF-8");
        let (en_keys, zero_arg_keys, param_keys) = parse_ftl_keys_and_vars(en_raw, "en");
        assert_eq!(
            zero_arg_keys.len() + param_keys.len(),
            en_keys.len(),
            "every English key must be classified as zero-arg or parameterized"
        );

        for (locale, lang, _) in &discovered_embedded_locales() {
            let isolated_loader = load_isolated_locale(lang, locale);

            for key in &zero_arg_keys {
                let rendered = isolated_loader
                    .with_fluent_message_and_bundle(key, |msg, bundle| {
                        let pattern = msg.value().unwrap_or_else(|| {
                            panic!("zero-arg key `{locale}/{key}` must have a value pattern")
                        });
                        let mut errors = Vec::new();
                        let out = bundle.format_pattern(pattern, None, &mut errors);
                        assert!(
                            errors.is_empty(),
                            "Fluent formatting errors for `{locale}/{key}`: {errors:?}"
                        );
                        out.into_owned()
                    })
                    .unwrap_or_else(|| panic!("missing parsed Fluent message `{locale}/{key}`"));
                assert_clean_no_leaks(locale, key, &rendered);
            }

            for (key, vars) in &param_keys {
                let args: HashMap<&str, &str> =
                    vars.iter().map(|var| (var.as_str(), "42")).collect();
                let rendered = isolated_loader.get_args(key, args);
                assert_clean_no_leaks(locale, key, &rendered);
            }

            for &count in PLURAL_TEST_COUNTS {
                assert_all_24_plural_keys_for_count(&isolated_loader, locale, count);
            }

            if locale == "ru" || locale == "pl" {
                let form_one =
                    i18n_embed_fl::fl!(isolated_loader, "tab-sensors-fans-count", count = 1_u32);
                let form_few =
                    i18n_embed_fl::fl!(isolated_loader, "tab-sensors-fans-count", count = 2_u32);
                let form_many =
                    i18n_embed_fl::fl!(isolated_loader, "tab-sensors-fans-count", count = 5_u32);
                let strip_digits = |s: &str| -> String {
                    s.chars()
                        .filter(|c| !c.is_ascii_digit())
                        .collect::<String>()
                        .trim()
                        .to_owned()
                };
                let distinct_stems = BTreeSet::from([
                    strip_digits(&form_one),
                    strip_digits(&form_few),
                    strip_digits(&form_many),
                ]);
                assert_eq!(
                    distinct_stems.len(),
                    3,
                    "Slavic locale `{locale}` `tab-sensors-fans-count` must produce 3 distinct plural forms for 1/2/5, got: {form_one:?}, {form_few:?}, {form_many:?}"
                );
            }
        }
    }

    #[test]
    fn locale_negotiation_maps_regional_tags_and_falls_back_to_english() {
        const REGIONAL_CASES: &[(&str, &str)] = &[
            ("de-DE", "de"),
            ("es-ES", "es"),
            ("es-MX", "es"),
            ("fr-FR", "fr"),
            ("pt-BR", "pt-BR"),
            ("ru-RU", "ru"),
            ("zh-CN", "zh-Hans"),
            ("zh-SG", "zh-Hans"),
            ("pl-PL", "pl"),
            ("it-IT", "it"),
            ("ja-JP", "ja"),
            ("ko-KR", "ko"),
        ];

        let embedded_codes: BTreeSet<String> = discovered_embedded_locales()
            .into_iter()
            .map(|(code, _, _)| code)
            .collect();
        let expected_codes: BTreeSet<String> =
            WAVE1_LOCALES.iter().map(|&code| code.to_owned()).collect();
        assert_eq!(
            embedded_codes, expected_codes,
            "discovered embedded locales must equal the exact 11 Wave-1 locale set"
        );

        let assert_negotiates = |requested: &str, expected: &str| {
            let req_lang: LanguageIdentifier = requested
                .parse()
                .unwrap_or_else(|err| panic!("invalid test request tag `{requested}`: {err}"));
            let exp_lang: LanguageIdentifier = expected
                .parse()
                .unwrap_or_else(|err| panic!("invalid expected tag `{expected}`: {err}"));

            let isolated_loader: FluentLanguageLoader = fluent_language_loader!();
            let selected = DefaultLocalizer::new(&isolated_loader, &Localizations)
                .select(&[req_lang])
                .unwrap_or_else(|err| {
                    panic!("DefaultLocalizer::select failed for `{requested}`: {err}")
                });
            assert_eq!(
                selected.first(),
                Some(&exp_lang),
                "requested `{requested}` should negotiate primary locale `{expected}`, got {selected:?}"
            );
            assert_eq!(
                isolated_loader.current_language(),
                exp_lang,
                "isolated loader current_language mismatch for `{requested}`"
            );
            isolated_loader.set_use_isolating(false);
            assert_eq!(isolated_loader.get("app-name"), "Pulse");
        };

        // Always verify English regional negotiation and unknown-locale fallback.
        assert_negotiates("en-US", "en");
        assert_negotiates("xx-YY", "en");

        // Verify all 12 regional mappings actively negotiate without skipping any Wave-1 locale.
        assert_eq!(REGIONAL_CASES.len(), 12);
        let mut tested = 0_usize;
        for &(requested, expected) in REGIONAL_CASES {
            assert!(
                embedded_codes.contains(expected),
                "expected Wave-1 target locale `{expected}` for `{requested}` must be embedded"
            );
            assert_negotiates(requested, expected);
            tested += 1;
        }
        assert_eq!(
            tested,
            REGIONAL_CASES.len(),
            "all 12 regional negotiation pairs must be actively tested"
        );
    }
}
