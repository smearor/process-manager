//! `profile` - contract-profile save/apply/list/delete; `list`
//! renders a one-column table of profile names.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use process_manager_client::model::Label;

use crate::args::ProfileArgs;
use crate::args::ProfileCommand;
use crate::out;

/// Runs the selected profile operation.
pub async fn run(client: &ProcessManagerClient, args: &ProfileArgs, json: bool) -> Result<(), ClientError> {
    match &args.command {
        ProfileCommand::Save(save) => {
            let saved = client.save_contract_profile(save.id.into(), &save.name).await?;
            out::emit(json, &saved, |saved| println!("{saved}"));
            saved.then_some(()).ok_or_else(|| ClientError::Protocol("no profile was saved".into()))
        }
        ProfileCommand::Apply(apply) => {
            let ids = client.apply_contract_profile(&Label::new(&apply.label), &apply.name).await?;
            if ids.is_empty() {
                return Err(ClientError::Protocol("no process ran under the label".into()));
            }
            out::emit(json, &ids, |ids| {
                println!("{}", ids.iter().map(|id| id.raw().to_string()).collect::<Vec<_>>().join(", "));
            });
            Ok(())
        }
        ProfileCommand::List(list) => {
            let profiles = client.contract_profiles(&list.application).await?;
            out::emit_table(json, &profiles, &["name"], |profile| vec![profile.name.as_str().to_string()]);
            Ok(())
        }
        ProfileCommand::Delete(delete) => {
            let deleted = client.delete_contract_profile(&delete.application, &delete.name).await?;
            out::emit(json, &deleted, |deleted| println!("{deleted}"));
            deleted.then_some(()).ok_or_else(|| ClientError::Protocol("profile not found".into()))
        }
    }
}
