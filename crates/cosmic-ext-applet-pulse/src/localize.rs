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
    use std::collections::BTreeSet;

    use pulse_config::{
        BatteryPillConfig, CpuPillConfig, FanSensorPillConfig, GpuPillConfig, MemoryPillConfig,
        NetworkPillConfig, SeparatorStyle, StoragePillConfig,
    };

    use super::*;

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
}
