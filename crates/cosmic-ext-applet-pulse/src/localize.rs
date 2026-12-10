// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Fluent localization infrastructure (`i18n-embed` + `rust-embed`) and shared
//! localized display helpers for Pulse (`cosmic-ext-applet-pulse`).

use std::sync::{LazyLock, OnceLock};

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::{DefaultLocalizer, DesktopLanguageRequester, LanguageLoader, Localizer};
use pulse_config::{ContrastRating, LayoutPreset, PaletteId, TopBarItem};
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
#[allow(dead_code)]
pub fn contrast_rating_label(rating: ContrastRating) -> String {
    match rating {
        ContrastRating::AAA => fl!("contrast-aaa"),
        ContrastRating::AA => fl!("contrast-aa"),
        ContrastRating::LargeAA => fl!("contrast-aa-large"),
        ContrastRating::Low => fl!("contrast-low"),
    }
}

/// Localized display name for a curated [`PaletteId`].
#[allow(dead_code)]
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
#[allow(dead_code)]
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
#[allow(dead_code)]
pub fn layout_preset_display_name(preset: LayoutPreset) -> String {
    match preset {
        LayoutPreset::Minimalist => fl!("preset-minimalist"),
        LayoutPreset::PerformancePro => fl!("preset-performance-pro"),
        LayoutPreset::ThermalWatcher => fl!("preset-thermal-watcher"),
        LayoutPreset::PowerBar => fl!("preset-power-bar"),
        LayoutPreset::MicroRingsOnly => fl!("preset-micro-rings-only"),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn english_ftl_asset_is_embedded_and_parses_cleanly() {
        let asset = Localizations::get("en/cosmic_ext_applet_pulse.ftl")
            .expect("en/cosmic_ext_applet_pulse.ftl must be embedded");
        let raw = std::str::from_utf8(asset.data.as_ref()).expect("FTL file must be valid UTF-8");

        let mut declared_keys = BTreeSet::new();
        for line in raw.lines() {
            let trimmed = line.trim_start();
            if trimmed.is_empty()
                || trimmed.starts_with('#')
                || line.starts_with(' ')
                || line.starts_with('\t')
            {
                continue;
            }
            if let Some((key, _)) = line.split_once('=') {
                let key = key.trim();
                if !key.is_empty() && !key.starts_with('-') && !key.starts_with('.') {
                    assert!(
                        declared_keys.insert(key.to_owned()),
                        "duplicate Fluent message key `{key}` in cosmic_ext_applet_pulse.ftl"
                    );
                }
            }
        }

        assert!(
            !declared_keys.is_empty(),
            "English FTL catalog must define message keys"
        );

        let fallback = LANGUAGE_LOADER.fallback_language();
        let parsed_keys: BTreeSet<String> = LANGUAGE_LOADER.with_message_iter(fallback, |iter| {
            iter.map(|msg| msg.id.name.to_owned()).collect()
        });

        assert_eq!(
            parsed_keys, declared_keys,
            "every declared FTL key must parse cleanly without syntax errors"
        );
    }

    #[test]
    fn core_messages_and_enum_helpers_render_without_missing_placeholders() {
        let app_name = fl!("app-name");
        assert_eq!(app_name, "Pulse");
        assert!(!app_name.contains("No localization for id"));

        for palette in PaletteId::ALL {
            let label = palette_display_name(palette);
            assert_ne!(label, "");
            assert!(!label.contains("No localization for id"));
        }

        for preset in LayoutPreset::ALL {
            let label = layout_preset_display_name(preset);
            assert_ne!(label, "");
            assert!(!label.contains("No localization for id"));
        }

        for rating in [
            ContrastRating::AAA,
            ContrastRating::AA,
            ContrastRating::LargeAA,
            ContrastRating::Low,
        ] {
            let label = contrast_rating_label(rating);
            assert_ne!(label, "");
            assert!(!label.contains("No localization for id"));
        }
    }
}
