//! Shared helpers for tool and resource impls - serialization
//! shorthands and the `processmanager://` resource descriptor builder.

use rmcp::ErrorData;
use rmcp::model::Resource;

/// Serializes a value to pretty JSON for tool/resource output.
pub(crate) fn json_pretty<T: serde::Serialize + ?Sized>(value: &T) -> Result<String, ErrorData> {
    serde_json::to_string_pretty(value).map_err(|error| ErrorData::internal_error(format!("serialization failed: {error}"), None))
}

/// Describes one `processmanager://` resource in `resources/list`.
pub(crate) fn resource(uri: &str, name: &str, description: &str) -> Resource {
    Resource::new(uri, name).with_description(description).with_mime_type("application/json")
}
