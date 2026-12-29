//! Localization loader - Fluent assets under the workspace-root
//! `i18n/` directory (same convention as robofigure). `en` is the
//! fallback filling gaps in the negotiated locale.

smearor_commons_i18n::l10n_catalog! {
    loader,
    ("en", include_str!("../../../i18n/en/process-manager-gtk.ftl")),
    ("de", include_str!("../../../i18n/de/process-manager-gtk.ftl")),
}
