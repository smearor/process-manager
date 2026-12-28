//! Generic decoders over the [`DBusProperty`] contract vocabulary the
//! `io.smearor.*` model crates implement - one place validating wire
//! names as D-Bus member names before the typed per-interface match.

use std::fmt::Display;
use std::fmt::Formatter;

use smearor_commons_contract::DBusProperty;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::DBusVariantProperty;
use smearor_commons_contract::InvalidDBusName;
use zbus::OwnedVariant;

/// Decodes one `a{sv}` `(name, value)` entry via the interface's
/// `*Property` enum - unknown names (including input that is no valid
/// member name) and signature mismatches yield `None`.
pub(crate) fn decode_variant<T: DBusVariantProperty>(name: &str, value: &OwnedVariant) -> Option<T> {
    T::from_variant(&DBusPropertyName::try_new(name).ok()?, value)
}

/// Parses one `name=value` wire pair via the interface's `*Property`
/// enum - [`WireError`] tells a syntactically invalid member name from
/// a valid name with an unknown or unparsable payload.
pub(crate) fn parse_wire<T: DBusProperty>(name: &str, value: &str) -> Result<T, WireError<T::Error>> {
    let name = DBusPropertyName::try_new(name).map_err(WireError::Name)?;
    T::from_wire(&name, value).map_err(WireError::Value)
}

/// The failure modes of [`parse_wire`].
pub(crate) enum WireError<E> {
    /// The wire name is not a valid D-Bus member name at all.
    Name(InvalidDBusName),
    /// The name is valid but the property enum rejected the pair.
    Value(E),
}

impl<E: Display> Display for WireError<E> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Name(error) => error.fmt(f),
            Self::Value(error) => error.fmt(f),
        }
    }
}
