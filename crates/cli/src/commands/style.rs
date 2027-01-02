//! `style` - `io.smearor.Style1` contract calls.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use process_manager_client::StyleReportInput;
use process_manager_client::model::ProcessId;
use process_manager_client::theme_model::StyleProperty;

use crate::args::ReportArgs;
use crate::args::StyleArgs;
use crate::args::StyleCommand;
use crate::commands::rotation::emit;
use crate::commands::rotation::selector;
use crate::parse;

/// Runs the selected style contract operation.
pub async fn run(client: &ProcessManagerClient, args: &StyleArgs, json: bool) -> Result<(), ClientError> {
    match &args.command {
        StyleCommand::SetColorScheme(set) => emit(json, client.set_color_scheme(&selector(&set.selector)?, set.instance.instance(), set.scheme).await?),
        StyleCommand::SetThemeName(set) => emit(
            json,
            client
                .set_theme_name(&selector(&set.selector)?, set.instance.instance(), set.name.clone().into_string())
                .await?,
        ),
        StyleCommand::SetNamedColors(set) => emit(
            json,
            client
                .set_named_colors(
                    &selector(&set.selector)?,
                    set.instance.instance(),
                    parse::named_colors(&set.colors).map_err(ClientError::Protocol)?,
                )
                .await?,
        ),
        StyleCommand::SetStylesheet(set) => emit(
            json,
            client
                .set_stylesheet(&selector(&set.selector)?, set.instance.instance(), set.css.clone().into_string())
                .await?,
        ),
        StyleCommand::SetStyleMode(set) => emit(json, client.set_style_mode(&selector(&set.selector)?, set.instance.instance(), set.mode).await?),
        StyleCommand::Report(report) => emit(json, report_batch(client, report).await?),
    }
}

/// Parses the `PROPERTY=VALUE` pairs into `StyleProperty`s and
/// submits the `report_style` batch.
async fn report_batch(client: &ProcessManagerClient, args: &ReportArgs) -> Result<bool, ClientError> {
    let properties: Vec<StyleProperty> = args
        .properties
        .iter()
        .map(|pair| parse::contract_property(pair))
        .collect::<Result<_, _>>()
        .map_err(ClientError::Protocol)?;
    client
        .report_style(ProcessId::from(args.id), args.instance.instance(), properties.into_iter().collect::<StyleReportInput>())
        .await
}
