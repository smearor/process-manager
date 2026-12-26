use serde::Deserialize;
use serde::Serialize;

/// One `io.smearor.*` contract a managed process can serve on its own
/// bus name.
///
/// The D-Bus discovery resolves which of these a child actually
/// exposes by introspecting the fixed object paths; clients read the
/// result from [`ProcessInfo::capabilities`](crate::ProcessInfo::capabilities).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "async-graphql", graphql(rename_items = "snake_case"))]
#[must_use]
pub enum SmearorInterface {
    /// `io.smearor.Rotation1` - view rotation, fill mode and animation
    /// control served by smearor-rotation.
    Rotation,

    /// `io.smearor.Surface1` - background opacity/color, click-through
    /// and child-surface variants served by smearor-translucency.
    Surface,

    /// `io.smearor.Style1` - color scheme, theme name and named colors
    /// served by smearor-theme.
    Style,

    /// `io.smearor.Presentation1` - surface mode, layer level and
    /// exclusive zone served by smearor-presentation.
    Presentation,
}

impl SmearorInterface {
    /// Every contract the discovery probe knows about, in stable order.
    pub const ALL: [Self; 4] = [Self::Rotation, Self::Surface, Self::Style, Self::Presentation];

    /// The interface name as it appears in D-Bus introspection XML.
    pub fn dbus_name(self) -> &'static str {
        match self {
            Self::Rotation => "io.smearor.Rotation1",
            Self::Surface => "io.smearor.Surface1",
            Self::Style => "io.smearor.Style1",
            Self::Presentation => "io.smearor.Presentation1",
        }
    }

    /// The fixed object path the contract is served under on the
    /// child's own bus name.
    pub fn object_path(self) -> &'static str {
        match self {
            Self::Rotation => "/io/smearor/Rotation",
            Self::Surface => "/io/smearor/Surface",
            Self::Style => "/io/smearor/Style",
            Self::Presentation => "/io/smearor/Presentation",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dbus_names_match_object_paths() {
        for interface in SmearorInterface::ALL {
            let path_tail = interface.object_path().rsplit('/').next().unwrap_or_default();
            let name_tail = interface.dbus_name().strip_prefix("io.smearor.").unwrap_or_default();
            assert_eq!(name_tail.trim_end_matches('1'), path_tail);
        }
    }

    #[test]
    fn test_serde_names() {
        assert_eq!(serde_json::to_string(&SmearorInterface::Rotation).unwrap_or_default(), "\"rotation\"");
        assert_eq!(serde_json::to_string(&SmearorInterface::Surface).unwrap_or_default(), "\"surface\"");
        assert_eq!(serde_json::to_string(&SmearorInterface::Style).unwrap_or_default(), "\"style\"");
        assert_eq!(serde_json::to_string(&SmearorInterface::Presentation).unwrap_or_default(), "\"presentation\"");
    }
}
