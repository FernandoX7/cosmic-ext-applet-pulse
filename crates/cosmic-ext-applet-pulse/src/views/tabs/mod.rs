// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fernando Ramirez

//! Shared state, view context, and Frosted-Glass-safe COSMIC UI primitives for Pulse's
//! 7 detailed telemetry tabs (`CPU`, `GPU`, `Sensors`, `Storage`, `Memory`, `Network`, `Power`).

pub(crate) mod tab_cpu;
pub(crate) mod tab_gpu;
pub(crate) mod tab_memory;
pub(crate) mod tab_net;
pub(crate) mod tab_power;
pub(crate) mod tab_sensors;
pub(crate) mod tab_storage;

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::time::Instant;

use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use cosmic::iced::widget::text::Wrapping;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding};
use cosmic::{Element, font, theme, widget};
use pulse_config::{
    ColorResolver, ColorSpec, FanSensorPillConfig, FanSensorTarget, MetricThresholdInput, ModuleId,
    PresetSwatch, PulseConfig, ResolvedModuleColors, Rgba8, TabId, ThemeContext, TopBarItem,
};
use pulse_telemetry::{HistoryPoint, NetworkInterfaceSnapshot, SystemSnapshot};

use crate::applet::Message;
use crate::fl;
use crate::icons::PulseIcon;
use crate::widgets::charts::{TabCacheInputs, TabChartCaches, TabInvalidation};
use crate::widgets::{
    bento_card, bento_card_header, bento_card_with_accent, muted_caption, rgba8_to_color,
};

/// Maximum scrollable body height (in logical pixels) for detail tabs inside the 440 px popover.
pub(crate) const TAB_SCROLL_MAX_HEIGHT: f32 = 500.0;

/// Maximum per-disk / per-NIC rolling throughput samples retained while the popover is open.
pub(crate) const TAB_DEVICE_HISTORY_CAPACITY: usize = 60;

/// Device-count threshold above which `TabUiState::record_snapshot` switches from
/// zero-allocation linear key checks to a borrowed `HashSet<&str>` to avoid O(N²) pruning.
const LINEAR_RETAIN_THRESHOLD: usize = 16;

/// Selectable time-series window for CPU and Memory detail tab area sparklines.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum HistoryRange {
    /// 60-second window (1 sample/sec, full resolution).
    #[default]
    Sec60,
    /// 5-minute window (300s ring downsampled cleanly into 60 points).
    Min5,
}

impl HistoryRange {
    /// Short localized pill label for [`history_range_toggle`].
    #[allow(dead_code)]
    pub(crate) fn label(self) -> String {
        match self {
            Self::Sec60 => fl!("tabs-history-range-60s"),
            Self::Min5 => fl!("tabs-history-range-5m"),
        }
    }
}

/// Transient interactive UI state, per-device rolling throughput histories, and dedicated
/// `canvas::Cache` slots for all 7 detail tabs.
///
/// Owned by [`crate::applet::PulseApplet`]. Transient histories and caches are cleared in
/// [`Self::clear_transient_on_close`] whenever the popover closes to guarantee zero-leak RSS.
#[derive(Debug)]
pub(crate) struct TabUiState {
    /// Selected history range (`60s` / `5m`) on the CPU tab.
    pub(crate) cpu_history_range: HistoryRange,
    /// Selected history range (`60s` / `5m`) on the Memory tab.
    pub(crate) memory_history_range: HistoryRange,
    /// User-selected GPU identifier on the GPU tab (PCI BDF or DRM card name; `None` = auto).
    pub(crate) selected_gpu_key: Option<String>,
    /// Per-disk 60-sample `(read_bytes_per_sec, write_bytes_per_sec)` rolling histories keyed by block name.
    pub(crate) disk_histories: BTreeMap<String, VecDeque<(f64, f64)>>,
    /// Per-NIC 60-sample `(rx_bytes_per_sec, tx_bytes_per_sec)` rolling histories keyed by interface name.
    pub(crate) nic_histories: BTreeMap<String, VecDeque<(f64, f64)>>,
    /// Per-NIC session byte baselines `(rx_bytes_total, tx_bytes_total)` captured on first sight while open.
    pub(crate) nic_session_baselines: BTreeMap<String, (u64, u64)>,
    /// Monotonic timestamp of the most recent fresh `UDisks2` SMART update.
    pub(crate) smart_last_refreshed_at: Option<Instant>,
    /// `true` while an explicit user-triggered `Message::RefreshSmart` query is in flight.
    pub(crate) smart_refreshing: bool,
    /// Dedicated `canvas::Cache` handles for all 7 detail tabs.
    pub(crate) caches: TabChartCaches,
}

impl Default for TabUiState {
    fn default() -> Self {
        Self::new()
    }
}

impl TabUiState {
    /// Creates a new [`TabUiState`] with sensible defaults (60s history ranges).
    pub(crate) fn new() -> Self {
        Self {
            cpu_history_range: HistoryRange::Sec60,
            memory_history_range: HistoryRange::Sec60,
            selected_gpu_key: None,
            disk_histories: BTreeMap::new(),
            nic_histories: BTreeMap::new(),
            nic_session_baselines: BTreeMap::new(),
            smart_last_refreshed_at: None,
            smart_refreshing: false,
            caches: TabChartCaches::new(),
        }
    }

    /// Appends per-disk and per-NIC throughput samples from `snap` into bounded 60-sample
    /// rolling queues and captures per-NIC session byte baselines (call only while popover is
    /// open and unpaused).
    ///
    /// Steady-state ticks perform zero `String` key clones because existing map entries are
    /// updated via `&str` lookup (`get_mut`) rather than `.entry(name.clone())`.
    pub(crate) fn record_snapshot(&mut self, snap: &SystemSnapshot) {
        if !snap.storage.disks.is_empty() {
            for disk in &snap.storage.disks {
                let read = sanitize_rate(disk.read_bytes_per_sec);
                let write = sanitize_rate(disk.write_bytes_per_sec);
                if let Some(q) = self.disk_histories.get_mut(disk.name.as_str()) {
                    push_bounded_rate(q, read, write);
                } else {
                    let mut q = VecDeque::with_capacity(TAB_DEVICE_HISTORY_CAPACITY);
                    q.push_back((read, write));
                    self.disk_histories.insert(disk.name.clone(), q);
                }
            }
            if self.disk_histories.len() <= LINEAR_RETAIN_THRESHOLD
                && snap.storage.disks.len() <= LINEAR_RETAIN_THRESHOLD
            {
                self.disk_histories
                    .retain(|name, _| snap.storage.disks.iter().any(|d| d.name == *name));
            } else {
                let live_disks: HashSet<&str> =
                    snap.storage.disks.iter().map(|d| d.name.as_str()).collect();
                self.disk_histories
                    .retain(|name, _| live_disks.contains(name.as_str()));
            }
        }

        if !snap.network.interfaces.is_empty() {
            for nic in &snap.network.interfaces {
                let rx = sanitize_rate(nic.rx_bytes_per_sec);
                let tx = sanitize_rate(nic.tx_bytes_per_sec);
                if let Some(q) = self.nic_histories.get_mut(nic.name.as_str()) {
                    push_bounded_rate(q, rx, tx);
                } else {
                    let mut q = VecDeque::with_capacity(TAB_DEVICE_HISTORY_CAPACITY);
                    q.push_back((rx, tx));
                    self.nic_histories.insert(nic.name.clone(), q);
                }

                if let Some(baseline) = self.nic_session_baselines.get_mut(nic.name.as_str()) {
                    if nic.rx_bytes_total < baseline.0 {
                        baseline.0 = nic.rx_bytes_total;
                    }
                    if nic.tx_bytes_total < baseline.1 {
                        baseline.1 = nic.tx_bytes_total;
                    }
                } else {
                    self.nic_session_baselines
                        .insert(nic.name.clone(), (nic.rx_bytes_total, nic.tx_bytes_total));
                }
            }
            if self.nic_histories.len() <= LINEAR_RETAIN_THRESHOLD
                && self.nic_session_baselines.len() <= LINEAR_RETAIN_THRESHOLD
                && snap.network.interfaces.len() <= LINEAR_RETAIN_THRESHOLD
            {
                self.nic_histories
                    .retain(|name, _| snap.network.interfaces.iter().any(|n| n.name == *name));
                self.nic_session_baselines
                    .retain(|name, _| snap.network.interfaces.iter().any(|n| n.name == *name));
            } else {
                let live_nics: HashSet<&str> = snap
                    .network
                    .interfaces
                    .iter()
                    .map(|n| n.name.as_str())
                    .collect();
                self.nic_histories
                    .retain(|name, _| live_nics.contains(name.as_str()));
                self.nic_session_baselines
                    .retain(|name, _| live_nics.contains(name.as_str()));
            }
        }
    }

    /// Returns `(session_rx_bytes, session_tx_bytes)` transferred since the popover opened for `nic`.
    #[allow(dead_code)]
    pub(crate) fn nic_session_bytes(&self, nic: &NetworkInterfaceSnapshot) -> (u64, u64) {
        self.nic_session_baselines
            .get(&nic.name)
            .map_or((0, 0), |&(base_rx, base_tx)| {
                (
                    nic.rx_bytes_total.saturating_sub(base_rx),
                    nic.tx_bytes_total.saturating_sub(base_tx),
                )
            })
    }

    /// Selectively invalidates ONLY the mutated `canvas::Cache` slots belonging to `active_tab`,
    /// keeping unchanged charts and inactive tabs cached across 1 Hz ticks.
    #[allow(dead_code)]
    pub(crate) fn invalidate_caches_for_active_tab(
        &mut self,
        active_tab: TabId,
        snap: &SystemSnapshot,
        history_60s: &[HistoryPoint],
        history_300s: &[HistoryPoint],
        config: Option<&PulseConfig>,
        generation: u64,
    ) -> TabInvalidation {
        let inputs = TabCacheInputs {
            cpu_history_range: self.cpu_history_range,
            memory_history_range: self.memory_history_range,
            selected_gpu_key: self.selected_gpu_key.as_deref(),
            disk_histories: &self.disk_histories,
            nic_histories: &self.nic_histories,
            config,
        };
        self.caches.invalidate_for_active_tab(
            active_tab,
            snap,
            history_60s,
            history_300s,
            inputs,
            generation,
        )
    }

    /// Drops all transient per-device rolling histories, session baselines, and canvas caches
    /// when the popover closes so closed-idle RSS stays leak-free.
    pub(crate) fn clear_transient_on_close(&mut self) {
        self.disk_histories.clear();
        self.nic_histories.clear();
        self.nic_session_baselines.clear();
        self.smart_refreshing = false;
        self.caches.clear_all();
    }
}

/// Shared read-only view context passed to every detail tab (`tab_*::view`).
#[derive(Debug)]
pub(crate) struct TabContext<'a> {
    /// Active persisted Pulse configuration (`units`, `theme`, `alerts`, `sensor_aliases`, etc.).
    pub(crate) config: &'a PulseConfig,
    /// Latest live telemetry snapshot (or frozen snapshot while paused).
    pub(crate) snapshot: &'a SystemSnapshot,
    /// Chronological 60-second time-series history (oldest to newest).
    #[allow(dead_code)]
    pub(crate) history_60s: &'a [HistoryPoint],
    /// Chronological 300-second (5-minute) time-series history (populated on `Cpu` and `Memory`).
    #[allow(dead_code)]
    pub(crate) history_300s: &'a [HistoryPoint],
    /// Current COSMIC desktop popover theme context.
    #[allow(dead_code)]
    pub(crate) theme_ctx: ThemeContext,
    /// Pre-built 3-tier color resolver for the active palette and theme context.
    pub(crate) resolver: ColorResolver,
    /// Transient per-tab UI state, per-device histories, and dedicated chart caches.
    #[allow(dead_code)]
    pub(crate) ui_state: &'a TabUiState,
    /// Whether live telemetry updates are currently paused in the popover.
    #[allow(dead_code)]
    pub(crate) paused: bool,
    /// Whether Pulse is running inside a Flatpak sandbox.
    #[allow(dead_code)]
    pub(crate) in_flatpak: bool,
}

impl<'a> TabContext<'a> {
    /// Constructs a [`TabContext`] with a pre-built [`ColorResolver`].
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        config: &'a PulseConfig,
        snapshot: &'a SystemSnapshot,
        history_60s: &'a [HistoryPoint],
        history_300s: &'a [HistoryPoint],
        theme_ctx: ThemeContext,
        ui_state: &'a TabUiState,
        paused: bool,
        in_flatpak: bool,
    ) -> Self {
        let resolver = ColorResolver::from_theme_config(theme_ctx, &config.theme);
        Self {
            config,
            snapshot,
            history_60s,
            history_300s,
            theme_ctx,
            resolver,
            ui_state,
            paused,
            in_flatpak,
        }
    }

    /// Resolves the 3-tier WCAG-guarded color set for `module` with optional threshold input.
    pub(crate) fn module_colors(
        &self,
        module: ModuleId,
        metric: Option<MetricThresholdInput>,
    ) -> ResolvedModuleColors {
        self.resolver
            .resolve_module(module, &self.config.theme, metric)
    }

    /// Resolves a semantic [`PresetSwatch`] honoring the user's WCAG contrast guard setting.
    #[allow(dead_code)]
    pub(crate) fn guarded_swatch(&self, swatch: PresetSwatch) -> Rgba8 {
        let spec = ColorSpec::Preset(swatch);
        if self.config.theme.contrast_guard_enabled {
            self.resolver.resolve_with_contrast_guard(
                &spec,
                None,
                self.resolver.theme().bg_base,
                f64::from(self.config.theme.effective_min_contrast_ratio()),
            )
        } else {
            self.resolver.resolve(&spec, None)
        }
    }

    /// Returns the appropriate history slice for `range` (`history_300s` for `Min5` when
    /// populated, falling back cleanly to `history_60s`).
    #[allow(dead_code)]
    pub(crate) fn history_for_range(&self, range: HistoryRange) -> &'a [HistoryPoint] {
        match range {
            HistoryRange::Min5 if !self.history_300s.is_empty() => self.history_300s,
            HistoryRange::Sec60 | HistoryRange::Min5 => self.history_60s,
        }
    }
}

// ============================================================================
// Shared Frosted-Glass-Safe COSMIC UI Helpers for Detail Tabs
// ============================================================================

/// Wraps a detail tab's vertical layout in a bounded, Frosted-Glass-safe vertical scroll container
/// capped at [`TAB_SCROLL_MAX_HEIGHT`] (`500 px`) so tall sensor/core trees never overflow the panel.
pub(crate) fn tab_scroll<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let padded = widget::container(content)
        .width(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: 4.0,
            bottom: 0.0,
            left: 0.0,
        });

    let scroller = widget::scrollable(padded)
        .direction(Direction::Vertical(
            Scrollbar::new().width(5).scroller_width(5).spacing(4),
        ))
        .width(Length::Fill)
        .height(Length::Shrink);

    widget::container(scroller)
        .width(Length::Fill)
        .max_height(TAB_SCROLL_MAX_HEIGHT)
        .into()
}

/// Wraps `content` in a flat, Frosted-Glass-safe non-interactive section card container.
pub(crate) fn section_card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    bento_card(content).into()
}

/// Wraps `content` in a Frosted-Glass-safe section card with an optional status accent border.
#[allow(dead_code)]
pub(crate) fn section_card_with_accent<'a>(
    content: impl Into<Element<'a, Message>>,
    accent_border: Option<Rgba8>,
) -> Element<'a, Message> {
    bento_card_with_accent(content, accent_border).into()
}

/// Renders a consistent single-line section card header: tinted symbolic icon + title +
/// optional right-aligned badge, metric, or control.
pub(crate) fn section_header(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: impl Into<String>,
    right_accessory: Option<Element<'_, Message>>,
) -> Element<'_, Message> {
    bento_card_header(icon, icon_color, title, right_accessory)
}

/// Renders a two-column key-value telemetry row with muted left label and monospace right readout.
#[allow(dead_code)]
#[inline]
pub(crate) fn kv_row<'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    secondary_color: Rgba8,
    primary_color: Rgba8,
) -> Element<'a, Message> {
    kv_row_concrete(label.into(), value.into(), secondary_color, primary_color)
}

fn kv_row_concrete<'a>(
    label: String,
    value: String,
    secondary_color: Rgba8,
    primary_color: Rgba8,
) -> Element<'a, Message> {
    widget::row::with_capacity(3)
        .align_y(Alignment::Center)
        .spacing(8)
        .width(Length::Fill)
        .push(
            widget::text::caption(label)
                .size(11.0)
                .class(theme::Text::Color(rgba8_to_color(secondary_color))),
        )
        .push(widget::space::horizontal().width(Length::Fill))
        .push(mono_text_concrete(value, 11.5, primary_color))
        .into()
}

/// Renders single-line tabular monospace text colored with `color`.
#[allow(dead_code)]
#[inline]
pub(crate) fn mono_text<'a>(
    text: impl Into<String>,
    size: f32,
    color: Rgba8,
) -> Element<'a, Message> {
    mono_text_concrete(text.into(), size, color)
}

fn mono_text_concrete<'a>(text: String, size: f32, color: Rgba8) -> Element<'a, Message> {
    widget::text::caption(text)
        .size(size)
        .font(font::mono())
        .wrapping(Wrapping::None)
        .class(theme::Text::Color(rgba8_to_color(color)))
        .into()
}

/// Renders a compact accessible `60s | 5m` segmented toggle for CPU / Memory history sparklines.
#[allow(dead_code)]
pub(crate) fn history_range_toggle<'a>(
    active: HistoryRange,
    on_select: impl Fn(HistoryRange) -> Message,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(2);

    for range in [HistoryRange::Sec60, HistoryRange::Min5] {
        let is_active = active == range;
        let label = range.label();
        let desc = match range {
            HistoryRange::Sec60 => fl!("tabs-history-range-60s-desc"),
            HistoryRange::Min5 => fl!("tabs-history-range-5m-desc"),
        };
        row = row.push(
            widget::button::custom(
                widget::text::caption(label.clone())
                    .size(10.5)
                    .font(if is_active {
                        font::semibold()
                    } else {
                        font::default()
                    })
                    .wrapping(Wrapping::None),
            )
            .name(label)
            .description(desc)
            .selected(is_active)
            .padding(Padding::from([2, 6]))
            .on_press(on_select(range))
            .class(pill_button_class(is_active)),
        );
    }

    widget::container(row)
        .padding(Padding::from(1))
        .class(theme::Container::custom(history_toggle_container_style))
        .into()
}

fn history_toggle_container_style(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let base = Color::from(bg_layer.component.base);
    let fill = if theme.transparent {
        Color {
            a: base.a.min(0.42),
            ..base
        }
    } else {
        base.scale_alpha(0.65)
    };
    let border = if cosmic.is_high_contrast {
        Color::from(bg_layer.divider)
    } else {
        Color::from(bg_layer.divider).scale_alpha(0.45)
    };
    cosmic::iced::widget::container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(bg_layer.on.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: cosmic.corner_radii.radius_xs.into(),
        },
        snap: true,
        ..Default::default()
    }
}

/// Renders a compact accessible toggle or selector pill button (e.g. GPU picker, NIC filter,
/// `fdinfo` opt-in, or Pin-to-Top-Bar sensor toggle).
#[allow(dead_code)]
pub(crate) fn filter_pill_button<'a>(
    label: impl Into<String>,
    active: bool,
    a11y_description: impl Into<String>,
    on_press: Message,
) -> Element<'a, Message> {
    let text = label.into();
    widget::button::custom(
        widget::text::caption(text.clone())
            .size(10.5)
            .font(if active {
                font::semibold()
            } else {
                font::default()
            })
            .wrapping(Wrapping::None),
    )
    .name(text)
    .description(a11y_description.into())
    .selected(active)
    .padding(Padding::from([3, 7]))
    .on_press(on_press)
    .class(pill_button_class(active))
    .into()
}

/// Renders a compact accessible action button supporting an optional disabled state
/// (e.g. `"Refresh SMART"` / `"Refreshing…"`).
#[allow(dead_code)]
pub(crate) fn action_button<'a>(
    label: impl Into<String>,
    a11y_description: impl Into<String>,
    disabled: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let text = label.into();
    let mut btn = widget::button::custom(
        widget::text::caption(text.clone())
            .size(10.5)
            .font(font::semibold())
            .wrapping(Wrapping::None),
    )
    .name(text)
    .description(a11y_description.into())
    .padding(Padding::from([3, 8]))
    .class(pill_button_class(false));

    if !disabled {
        btn = btn.on_press(on_press);
    }

    btn.into()
}

/// Renders a Frosted-Glass-safe empty-state card with icon, title, and muted guidance subtitle.
pub(crate) fn empty_state_card<'a>(
    icon: PulseIcon,
    icon_color: Rgba8,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    secondary_color: Rgba8,
) -> Element<'a, Message> {
    let col = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(section_header(icon, icon_color, title, None))
        .push(muted_caption(subtitle, secondary_color));
    section_card(col)
}

/// Returns `true` if a canonical `hwmon` `sensor_key` is currently pinned as a
/// `TopBarItem::FanSensor` (`SpecificSensor`) on the user's COSMIC top bar.
#[allow(dead_code)]
pub(crate) fn is_sensor_pinned(config: &PulseConfig, sensor_key: &str) -> bool {
    config.top_bar.items.iter().any(|item| {
        matches!(
            item,
            TopBarItem::FanSensor(cfg)
                if matches!(&cfg.target, FanSensorTarget::SpecificSensor(k) if k == sensor_key)
        )
    })
}

/// Toggles pinning a specific `hwmon` sensor onto `items`, returning `true` if the sensor is
/// now pinned and `false` if an existing matching pin was removed.
pub(crate) fn toggle_pin_sensor_item(
    items: &mut Vec<TopBarItem>,
    sensor_key: String,
    label: &str,
) -> bool {
    let existing_idx = items.iter().position(|item| {
        matches!(
            item,
            TopBarItem::FanSensor(cfg)
                if matches!(&cfg.target, FanSensorTarget::SpecificSensor(k) if k == &sensor_key)
        )
    });
    if let Some(idx) = existing_idx {
        items.remove(idx);
        false
    } else {
        let trimmed = label.trim();
        let pill_label = (!trimmed.is_empty()).then(|| trimmed.to_owned());
        items.push(TopBarItem::FanSensor(FanSensorPillConfig {
            target: FanSensorTarget::SpecificSensor(sensor_key),
            label: pill_label,
            ..FanSensorPillConfig::default()
        }));
        true
    }
}

/// UTF-8 char-safe truncation appending `'…'` when `text` exceeds `max_chars`.
#[allow(dead_code)]
pub(crate) fn truncate_ellipsis(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[inline]
fn push_bounded_rate(q: &mut VecDeque<(f64, f64)>, a: f64, b: f64) {
    if q.len() >= TAB_DEVICE_HISTORY_CAPACITY {
        let _ = q.pop_front();
    }
    q.push_back((a, b));
}

fn sanitize_rate(bytes_per_sec: f64) -> f64 {
    if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        bytes_per_sec
    } else {
        0.0
    }
}

#[derive(Clone, Copy)]
enum PillPressState {
    Normal,
    Hovered,
    Pressed,
}

fn pill_button_style(
    active: bool,
    focused: bool,
    theme: &cosmic::Theme,
    press_state: PillPressState,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let bg_layer = cosmic.background(theme.transparent);
    let comp = &bg_layer.component;
    let hovered = matches!(
        press_state,
        PillPressState::Hovered | PillPressState::Pressed
    );
    let pressed = matches!(press_state, PillPressState::Pressed);

    let mut s = widget::button::Style::new();
    s.border_radius = cosmic.corner_radii.radius_xs.into();

    if active {
        s.background = Some(Background::Color(cosmic.accent.base.into()));
        s.text_color = Some(cosmic.accent.on.into());
        s.icon_color = Some(cosmic.accent.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = if focused {
            Color::from(cosmic.accent.on)
        } else {
            Color::from(cosmic.accent.base)
        };
    } else {
        let fill = if pressed {
            Color::from(comp.pressed)
        } else if hovered {
            Color::from(comp.hover)
        } else if theme.transparent {
            let base = Color::from(comp.base);
            Color {
                a: base.a.min(0.48),
                ..base
            }
        } else {
            Color::from(comp.base).scale_alpha(0.75)
        };
        let border = if focused {
            Color::from(cosmic.accent.base)
        } else if cosmic.is_high_contrast {
            Color::from(bg_layer.divider)
        } else {
            Color::from(bg_layer.divider).scale_alpha(if hovered { 0.80 } else { 0.45 })
        };
        s.background = Some(Background::Color(fill));
        s.text_color = Some(comp.on.into());
        s.icon_color = Some(comp.on.into());
        s.border_width = if focused { 1.5 } else { 1.0 };
        s.border_color = border;
    }
    s
}

fn pill_button_disabled_style(active: bool, theme: &cosmic::Theme) -> widget::button::Style {
    let mut style = pill_button_style(active, false, theme, PillPressState::Normal);
    if let Some(c) = style.text_color {
        style.text_color = Some(c.scale_alpha(0.50));
    }
    style
}

fn pill_active_normal(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(true, focused, theme, PillPressState::Normal)
}
fn pill_active_disabled(theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_disabled_style(true, theme)
}
fn pill_active_hovered(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(true, focused, theme, PillPressState::Hovered)
}
fn pill_active_pressed(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(true, focused, theme, PillPressState::Pressed)
}

fn pill_inactive_normal(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(false, focused, theme, PillPressState::Normal)
}
fn pill_inactive_disabled(theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_disabled_style(false, theme)
}
fn pill_inactive_hovered(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(false, focused, theme, PillPressState::Hovered)
}
fn pill_inactive_pressed(focused: bool, theme: &cosmic::Theme) -> widget::button::Style {
    pill_button_style(false, focused, theme, PillPressState::Pressed)
}

/// Zero-allocation button class using zero-sized `fn` items (avoids 4 `Box` heap allocs/button).
fn pill_button_class(active: bool) -> theme::Button {
    if active {
        theme::Button::Custom {
            active: Box::new(pill_active_normal),
            disabled: Box::new(pill_active_disabled),
            hovered: Box::new(pill_active_hovered),
            pressed: Box::new(pill_active_pressed),
        }
    } else {
        theme::Button::Custom {
            active: Box::new(pill_inactive_normal),
            disabled: Box::new(pill_inactive_disabled),
            hovered: Box::new(pill_inactive_hovered),
            pressed: Box::new(pill_inactive_pressed),
        }
    }
}

#[cfg(test)]
mod tests {
    use pulse_telemetry::DiskIoSnapshot;

    use super::*;

    #[test]
    fn tab_ui_state_tracks_bounded_histories_session_baselines_and_clears_on_close() {
        let mut ui = TabUiState::new();
        assert_eq!(ui.cpu_history_range, HistoryRange::Sec60);
        assert_eq!(ui.memory_history_range, HistoryRange::Sec60);

        let mut snap = SystemSnapshot::default();
        snap.storage.disks.push(DiskIoSnapshot {
            name: String::from("nvme0n1"),
            read_bytes_per_sec: 1024.0,
            write_bytes_per_sec: 512.0,
            ..Default::default()
        });
        snap.network.interfaces.push(NetworkInterfaceSnapshot {
            name: String::from("wlp1s0"),
            rx_bytes_per_sec: 2048.0,
            tx_bytes_per_sec: 256.0,
            rx_bytes_total: 10_000,
            tx_bytes_total: 5_000,
            ..Default::default()
        });

        for tick in 0..70_u64 {
            snap.network.interfaces[0].rx_bytes_total = 10_000 + tick * 100;
            snap.network.interfaces[0].tx_bytes_total = 5_000 + tick * 50;
            ui.record_snapshot(&snap);
        }

        assert_eq!(
            ui.disk_histories.get("nvme0n1").map(VecDeque::len),
            Some(TAB_DEVICE_HISTORY_CAPACITY)
        );
        assert_eq!(
            ui.nic_histories.get("wlp1s0").map(VecDeque::len),
            Some(TAB_DEVICE_HISTORY_CAPACITY)
        );
        assert_eq!(
            ui.nic_session_baselines.get("wlp1s0"),
            Some(&(10_000, 5_000))
        );
        assert_eq!(
            ui.nic_session_bytes(&snap.network.interfaces[0]),
            (6_900, 3_450)
        );

        ui.smart_refreshing = true;
        ui.clear_transient_on_close();
        assert!(ui.disk_histories.is_empty());
        assert!(ui.nic_histories.is_empty());
        assert!(ui.nic_session_baselines.is_empty());
        assert!(!ui.smart_refreshing);
    }

    #[test]
    fn toggle_pin_sensor_item_and_is_sensor_pinned_round_trip() {
        let mut cfg = PulseConfig::default();
        let key = "spd5118/10-0050/temp1";
        assert!(!is_sensor_pinned(&cfg, key));

        let initial_len = cfg.top_bar.items.len();
        assert!(toggle_pin_sensor_item(
            &mut cfg.top_bar.items,
            key.to_owned(),
            "DDR5 DIMM A",
        ));
        assert!(is_sensor_pinned(&cfg, key));
        assert_eq!(cfg.top_bar.items.len(), initial_len + 1);
        assert!(matches!(
            cfg.top_bar.items.last(),
            Some(TopBarItem::FanSensor(f))
                if f.target == FanSensorTarget::SpecificSensor(key.to_owned())
                    && f.label.as_deref() == Some("DDR5 DIMM A")
        ));

        // Toggling again removes the pinned sensor cleanly.
        assert!(!toggle_pin_sensor_item(
            &mut cfg.top_bar.items,
            key.to_owned(),
            "DDR5 DIMM A",
        ));
        assert!(!is_sensor_pinned(&cfg, key));
        assert_eq!(cfg.top_bar.items.len(), initial_len);
    }

    #[test]
    fn tab_ui_state_prunes_stale_devices_above_linear_threshold_and_handles_counter_reset() {
        let mut ui = TabUiState::new();
        let mut snap = SystemSnapshot::default();
        for idx in 0..24_u32 {
            snap.storage.disks.push(DiskIoSnapshot {
                name: format!("nvme{idx}n1"),
                read_bytes_per_sec: f64::from(idx) * 1024.0,
                write_bytes_per_sec: 512.0,
                ..Default::default()
            });
            snap.network.interfaces.push(NetworkInterfaceSnapshot {
                name: format!("veth{idx}"),
                rx_bytes_per_sec: 1000.0,
                tx_bytes_per_sec: 500.0,
                rx_bytes_total: 10_000,
                tx_bytes_total: 5_000,
                ..Default::default()
            });
        }
        ui.record_snapshot(&snap);
        assert_eq!(ui.disk_histories.len(), 24);
        assert_eq!(ui.nic_histories.len(), 24);
        assert_eq!(ui.nic_session_baselines.len(), 24);

        // Steady tick + counter reset on veth0 + remove last 4 disks and last 6 NICs.
        snap.storage.disks.truncate(20);
        snap.network.interfaces.truncate(18);
        snap.network.interfaces[0].rx_bytes_total = 250;
        snap.network.interfaces[0].tx_bytes_total = 100;
        ui.record_snapshot(&snap);

        assert_eq!(ui.disk_histories.len(), 20);
        assert!(!ui.disk_histories.contains_key("nvme23n1"));
        assert_eq!(ui.nic_histories.len(), 18);
        assert_eq!(ui.nic_session_baselines.len(), 18);
        assert!(!ui.nic_histories.contains_key("veth23"));
        assert_eq!(ui.nic_session_baselines.get("veth0"), Some(&(250, 100)));

        // Delegated selective active-tab invalidation runs cleanly without borrow conflict.
        let cfg = PulseConfig::default();
        let hist = vec![HistoryPoint::from_snapshot(&snap)];
        let first =
            ui.invalidate_caches_for_active_tab(TabId::Storage, &snap, &hist, &[], Some(&cfg), 0);
        assert!(first.storage_device_sparklines.iter().all(|&b| b));
        let steady =
            ui.invalidate_caches_for_active_tab(TabId::Storage, &snap, &hist, &[], Some(&cfg), 0);
        assert!(!steady.any());
    }

    #[test]
    fn truncate_ellipsis_handles_multibyte_utf8_cleanly() {
        assert_eq!(truncate_ellipsis("short", 10), "short");
        assert_eq!(truncate_ellipsis("exact", 5), "exact");
        assert_eq!(truncate_ellipsis("abcdef", 5), "abcd…");
        assert_eq!(truncate_ellipsis("café-temp°C", 6), "café-…");
        assert_eq!(truncate_ellipsis("anything", 0), "");
    }
}
