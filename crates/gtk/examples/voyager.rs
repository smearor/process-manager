//! GraphQL Voyager on the daemon's live schema - introspects the
//! running `process-managerd` endpoint and renders the interactive
//! type graph in a WebKitGTK view. Endpoint and bearer token resolve
//! exactly like [`ProcessManagerClient`]'s: flag/`client.toml` first,
//! then `$XDG_RUNTIME_DIR/process-manager/auth.token`.
//!
//! ```sh
//! cargo run -p process-manager-gtk --example voyager
//! ```

use std::time::Duration;

use gtk4::glib;
use gtk4::prelude::*;
use process_manager_client::ClientToken;
use process_manager_client::Endpoint;
use webkit6::prelude::*;

/// The application id.
const APP_ID: &str = "io.smearor.ProcessManagerVoyager";

/// The standard GraphQL introspection query - the same document
/// Voyager's bundled `voyagerIntrospectionQuery` sends.
const INTROSPECTION_QUERY: &str = r#"
query IntrospectionQuery {
  __schema {
    queryType { name }
    mutationType { name }
    subscriptionType { name }
    types { ...FullType }
    directives { name description isRepeatable locations args { ...InputValue } }
  }
}
fragment FullType on __Type {
  kind name description specifiedByURL
  fields(includeDeprecated: true) {
    name description args { ...InputValue } type { ...TypeRef } isDeprecated deprecationReason
  }
  inputFields { ...InputValue }
  interfaces { ...TypeRef }
  enumValues(includeDeprecated: true) { name description isDeprecated deprecationReason }
  possibleTypes { ...TypeRef }
}
fragment InputValue on __InputValue {
  name description type { ...TypeRef } defaultValue isDeprecated deprecationReason
}
fragment TypeRef on __Type {
  kind name
  ofType {
    kind name
    ofType { kind name ofType { kind name ofType { kind name ofType { kind name ofType { kind name ofType { kind name } } } } } }
  }
}
"#;

/// Placeholder page while the introspection request is in flight.
const LOADING_HTML: &str = r#"<!doctype html>
<html><head><style>
  body { margin: 0; display: flex; align-items: center; justify-content: center;
         height: 100vh; font-family: sans-serif; background: #242424; color: #cccccc; }
</style></head><body><p>Introspecting the daemon's schema&hellip;</p></body></html>"#;

fn main() -> glib::ExitCode {
    let application = gtk4::Application::new(Some(APP_ID), Default::default());
    application.connect_activate(build_ui);
    application.run()
}

/// Window + toolbar: a WebView filling the content area and a reload
/// button that re-runs the introspection fetch.
fn build_ui(application: &gtk4::Application) {
    let settings = webkit6::Settings::new();
    settings.set_enable_developer_extras(true);
    let web_view = webkit6::WebView::builder().settings(&settings).hexpand(true).vexpand(true).build();

    let reload = gtk4::Button::with_label("Reload");
    let header = gtk4::HeaderBar::new();
    header.set_title_widget(Some(&gtk4::Label::new(Some("ProcessManager - GraphQL Voyager"))));
    header.pack_end(&reload);

    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content.append(&header);
    content.append(&web_view);

    let window = gtk4::ApplicationWindow::builder()
        .application(application)
        .default_width(1400)
        .default_height(900)
        .child(&content)
        .build();

    reload.connect_clicked({
        let web_view = web_view.clone();
        move |_| start_fetch(&web_view)
    });
    start_fetch(&web_view);
    window.present();
}

/// Runs the introspection request on a worker thread (the blocking
/// reqwest client must not sit on the GTK main context) and swaps the
/// rendered page in once the schema JSON arrives.
fn start_fetch(web_view: &webkit6::WebView) {
    web_view.load_html(LOADING_HTML, None);
    let (sender, receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = sender.send_blocking(fetch_introspection());
    });
    let web_view = web_view.clone();
    glib::MainContext::default().spawn_local(async move {
        if let Ok(result) = receiver.recv().await {
            match result {
                Ok(json) => web_view.load_html(&voyager_html(&json), None),
                Err(error) => web_view.load_html(&error_html(&error), None),
            }
        }
    });
}

/// POSTs the introspection query to the daemon endpoint; the bearer
/// token attaches when one resolves (flag, `client.toml` or the
/// daemon's token file).
fn fetch_introspection() -> Result<String, String> {
    let endpoint = Endpoint::resolve(None);
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|error| error.to_string())?;
    let mut request = client.post(endpoint.as_str()).json(&serde_json::json!({ "query": INTROSPECTION_QUERY }));
    if let Some(token) = ClientToken::resolve(None) {
        request = request.bearer_auth(token.as_str());
    }
    let response = request.send().map_err(|error| format!("cannot reach {endpoint}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("{endpoint} responded {}", response.status()));
    }
    response.text().map_err(|error| error.to_string())
}

/// The Voyager page: `voyager.standalone.js` (React bundled) from
/// jsDelivr renders the embedded introspection result - the fetch
/// already happened Rust-side, so no cross-origin request runs in the
/// WebView.
fn voyager_html(introspection_json: &str) -> String {
    // `</` inside the payload must not break out of the script tag.
    let introspection = introspection_json.replace("</", "<\\/");
    format!(
        r#"<!doctype html>
<html>
  <head>
    <meta charset="utf-8" />
    <style>
      body {{ height: 100%; margin: 0; width: 100%; overflow: hidden; }}
      #voyager {{ height: 100vh; }}
    </style>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/graphql-voyager/dist/voyager.css" />
    <script src="https://cdn.jsdelivr.net/npm/graphql-voyager/dist/voyager.standalone.js"></script>
  </head>
  <body>
    <div id="voyager">Rendering&hellip;</div>
    <script>
      const introspection = {introspection};
      GraphQLVoyager.renderVoyager(document.getElementById("voyager"), {{ introspection }});
    </script>
  </body>
</html>"#
    )
}

/// Shown when the introspection request fails - e.g. no daemon
/// running or an invalid token.
fn error_html(error: &str) -> String {
    let error = error.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<!doctype html>
<html><head><style>
  body {{ margin: 0; display: flex; align-items: center; justify-content: center;
         height: 100vh; font-family: sans-serif; background: #242424; color: #cccccc; }}
  code {{ color: #e8912d; }}
</style></head><body><p>Introspection failed: <code>{error}</code><br/>
Is <code>process-managerd</code> running?</p></body></html>"#
    )
}
